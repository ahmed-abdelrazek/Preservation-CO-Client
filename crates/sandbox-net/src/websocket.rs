//! Minimal pure-Rust RFC 6455 WebSocket client framing over TLS 1.3 streams.
use crate::Result;
use std::collections::VecDeque;
use std::io::{Error, ErrorKind, Read, Write};
use std::time::Instant;

const WS_GUID: &[u8] = b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const MAX_HTTP_HEADER_BYTES: usize = 8192;
const MAX_FRAME_PAYLOAD: usize = 65536;

/// RFC 3174 SHA-1 (used solely for RFC 6455 `Sec-WebSocket-Accept` verification).
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [
        0x6745_2301,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for block in msg.as_chunks::<64>().0 {
        let mut w = [0_u32; 80];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            *word = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5a82_7999_u32),
                20..=39 => (b ^ c ^ d, 0x6ed9_eba1_u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc_u32),
                _ => (b ^ c ^ d, 0xca62_c1d6_u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0_u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = u32::from(*chunk.get(1).unwrap_or(&0));
        let b2 = u32::from(*chunk.get(2).unwrap_or(&0));
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub(crate) fn accept_key(client_key_b64: &str) -> String {
    let mut input = Vec::with_capacity(client_key_b64.len() + WS_GUID.len());
    input.extend_from_slice(client_key_b64.as_bytes());
    input.extend_from_slice(WS_GUID);
    base64_encode(&sha1(&input))
}

fn format_host_header(host: &str, port: u16) -> String {
    let bracketed = if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_owned()
    };
    if port == 443 {
        bracketed
    } else {
        format!("{bracketed}:{port}")
    }
}

/// Blocking RFC 6455 binary WebSocket stream wrapping an underlying `Read + Write` stream.
pub struct WsStream<S: Read + Write> {
    inner: S,
    raw_buf: Vec<u8>,
    app_buf: VecDeque<u8>,
    closed: bool,
    in_fragment: bool,
}

impl<S: Read + Write> WsStream<S> {
    pub fn connect(
        mut stream: S,
        host: &str,
        port: u16,
        path: &str,
        nonce: [u8; 16],
        deadline: Instant,
        active: impl Fn() -> Result<()>,
    ) -> Result<Self> {
        let path = if path.is_empty() { "/" } else { path };
        if !path.starts_with('/') || path.contains(char::is_whitespace) || !path.is_ascii() {
            return Err("Invalid WebSocket path".into());
        }
        let key = base64_encode(&nonce);
        let expected_accept = accept_key(&key);
        let host_header = format_host_header(host, port);
        let request = format!(
            "GET {path} HTTP/1.1\r\n\
             Host: {host_header}\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Key: {key}\r\n\
             Sec-WebSocket-Version: 13\r\n\r\n"
        );
        stream.write_all(request.as_bytes())?;
        stream.flush()?;

        let mut response = Vec::with_capacity(512);
        let header_end = loop {
            active()?;
            if Instant::now() >= deadline {
                return Err(
                    Error::new(ErrorKind::TimedOut, "WebSocket handshake timed out").into(),
                );
            }
            if let Some(pos) = response.windows(4).position(|w| w == b"\r\n\r\n") {
                break pos + 4;
            }
            if response.len() >= MAX_HTTP_HEADER_BYTES {
                return Err("WebSocket handshake response exceeds header limit".into());
            }
            let mut chunk = [0_u8; 1024];
            match stream.read(&mut chunk) {
                Ok(0) => {
                    return Err(Error::new(
                        ErrorKind::UnexpectedEof,
                        "Server closed connection during WebSocket handshake",
                    )
                    .into());
                }
                Ok(n) => response.extend_from_slice(&chunk[..n]),
                Err(e)
                    if matches!(
                        e.kind(),
                        ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                    ) => {}
                Err(e) => return Err(e.into()),
            }
        };

        let header_text = std::str::from_utf8(&response[..header_end])
            .map_err(|_| "Invalid UTF-8 in WebSocket handshake response")?;
        let mut lines = header_text.split("\r\n");
        let status = lines.next().ok_or("Empty WebSocket handshake response")?;
        if !status.starts_with("HTTP/1.1 101") {
            return Err(format!("WebSocket upgrade rejected: {status}").into());
        }

        let mut has_upgrade = false;
        let mut has_connection = false;
        let mut accept_ok = false;
        for line in lines {
            if line.is_empty() {
                break;
            }
            let Some((name, value)) = line.split_once(':') else {
                continue;
            };
            let name = name.trim();
            let value = value.trim();
            if name.eq_ignore_ascii_case("upgrade") && value.eq_ignore_ascii_case("websocket") {
                has_upgrade = true;
            } else if name.eq_ignore_ascii_case("connection")
                && value
                    .split(',')
                    .any(|token| token.trim().eq_ignore_ascii_case("upgrade"))
            {
                has_connection = true;
            } else if name.eq_ignore_ascii_case("sec-websocket-accept") && value == expected_accept
            {
                accept_ok = true;
            }
        }
        if !has_upgrade || !has_connection || !accept_ok {
            return Err("Invalid WebSocket upgrade response headers".into());
        }

        let trailing = response.split_off(header_end);
        Ok(Self {
            inner: stream,
            raw_buf: trailing,
            app_buf: VecDeque::new(),
            closed: false,
            in_fragment: false,
        })
    }

    pub fn get_ref(&self) -> &S {
        &self.inner
    }

    fn write_masked_frame(&mut self, opcode: u8, payload: &[u8]) -> std::io::Result<()> {
        let mut mask = [0_u8; 4];
        crate::session::random(&mut mask)
            .map_err(|e| Error::other(format!("WebSocket mask RNG failed: {e}")))?;

        let mut frame = Vec::with_capacity(14 + payload.len());
        frame.push(0x80 | (opcode & 0x0f));
        let len = payload.len();
        if len <= 125 {
            frame.push(0x80 | (len as u8));
        } else if len <= 65535 {
            frame.push(0x80 | 126);
            frame.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "WebSocket payload exceeds 64 KiB",
            ));
        }
        frame.extend_from_slice(&mask);
        for (i, &byte) in payload.iter().enumerate() {
            frame.push(byte ^ mask[i & 3]);
        }
        self.inner.write_all(&frame)?;
        self.inner.flush()
    }

    pub fn send_binary(&mut self, payload: &[u8]) -> std::io::Result<()> {
        if self.closed {
            return Err(Error::new(ErrorKind::BrokenPipe, "WebSocket is closed"));
        }
        self.write_masked_frame(0x2, payload)
    }

    fn parse_next_frame(&mut self) -> std::io::Result<Option<bool>> {
        if self.raw_buf.len() < 2 {
            return Ok(None);
        }
        let b0 = self.raw_buf[0];
        let b1 = self.raw_buf[1];
        if b0 & 0x70 != 0 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "Unsupported WebSocket RSV bits",
            ));
        }
        if b1 & 0x80 != 0 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "Server sent masked WebSocket frame",
            ));
        }
        let fin = b0 & 0x80 != 0;
        let opcode = b0 & 0x0f;
        let len7 = b1 & 0x7f;
        let (header_len, payload_len) = match len7 {
            0..=125 => (2usize, usize::from(len7)),
            126 => {
                if self.raw_buf.len() < 4 {
                    return Ok(None);
                }
                let len = u16::from_be_bytes([self.raw_buf[2], self.raw_buf[3]]) as usize;
                (4usize, len)
            }
            _ => {
                if self.raw_buf.len() < 10 {
                    return Ok(None);
                }
                let len = u64::from_be_bytes(self.raw_buf[2..10].try_into().unwrap());
                if len > MAX_FRAME_PAYLOAD as u64 {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        "WebSocket frame exceeds 64 KiB",
                    ));
                }
                (10usize, len as usize)
            }
        };
        if payload_len > MAX_FRAME_PAYLOAD {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "WebSocket frame exceeds 64 KiB",
            ));
        }
        let total = header_len + payload_len;
        if self.raw_buf.len() < total {
            return Ok(None);
        }
        let payload = self.raw_buf[header_len..total].to_vec();
        self.raw_buf.drain(..total);

        match opcode {
            0x2 => {
                if self.in_fragment {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        "Unexpected binary frame during fragment",
                    ));
                }
                self.in_fragment = !fin;
                self.app_buf.extend(payload);
            }
            0x0 => {
                if !self.in_fragment {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        "Unexpected WebSocket continuation frame",
                    ));
                }
                self.in_fragment = !fin;
                self.app_buf.extend(payload);
            }
            0x8 => {
                if !fin || payload.len() > 125 {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        "Invalid WebSocket close frame",
                    ));
                }
                self.closed = true;
                let _ = self.write_masked_frame(0x8, &[]);
                return Ok(Some(true));
            }
            0x9 => {
                if !fin || payload.len() > 125 {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        "Invalid WebSocket ping frame",
                    ));
                }
                self.write_masked_frame(0xA, &payload)?;
            }
            0xA => {
                if !fin || payload.len() > 125 {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        "Invalid WebSocket pong frame",
                    ));
                }
            }
            _ => {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "Unsupported WebSocket opcode",
                ));
            }
        }
        Ok(Some(false))
    }
}

impl<S: Read + Write> Read for WsStream<S> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            if !self.app_buf.is_empty() {
                let count = buf.len().min(self.app_buf.len());
                for slot in &mut buf[..count] {
                    *slot = self.app_buf.pop_front().unwrap();
                }
                return Ok(count);
            }
            if self.closed {
                return Ok(0);
            }
            while let Some(eof) = self.parse_next_frame()? {
                if eof {
                    return Ok(0);
                }
                if !self.app_buf.is_empty() {
                    let count = buf.len().min(self.app_buf.len());
                    for slot in &mut buf[..count] {
                        *slot = self.app_buf.pop_front().unwrap();
                    }
                    return Ok(count);
                }
            }
            let mut chunk = [0_u8; 4096];
            match self.inner.read(&mut chunk) {
                Ok(0) => {
                    self.closed = true;
                    return Ok(0);
                }
                Ok(n) => self.raw_buf.extend_from_slice(&chunk[..n]),
                Err(e) => return Err(e),
            }
        }
    }
}

impl<S: Read + Write> Write for WsStream<S> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.send_binary(buf)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[derive(Default)]
    struct MockPipe {
        rx: Cursor<Vec<u8>>,
        tx: Vec<u8>,
        chunk_limit: Option<usize>,
        inject_would_block_once: bool,
    }

    impl Read for MockPipe {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.inject_would_block_once {
                self.inject_would_block_once = false;
                return Err(Error::new(ErrorKind::WouldBlock, "try again"));
            }
            let max = self.chunk_limit.unwrap_or(buf.len()).min(buf.len());
            self.rx.read(&mut buf[..max])
        }
    }

    impl Write for MockPipe {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.tx.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn server_frame(fin: bool, opcode: u8, payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        out.push((if fin { 0x80 } else { 0 }) | (opcode & 0x0f));
        if payload.len() <= 125 {
            out.push(payload.len() as u8);
        } else {
            out.push(126);
            out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
        }
        out.extend_from_slice(payload);
        out
    }

    fn unmask_client_frame(bytes: &[u8]) -> (u8, Vec<u8>) {
        let opcode = bytes[0] & 0x0f;
        assert_ne!(bytes[1] & 0x80, 0, "Client frame must be masked");
        let len7 = bytes[1] & 0x7f;
        let (off, len) = if len7 <= 125 {
            (2, usize::from(len7))
        } else {
            (4, u16::from_be_bytes([bytes[2], bytes[3]]) as usize)
        };
        let mask = &bytes[off..off + 4];
        let payload: Vec<u8> = bytes[off + 4..off + 4 + len]
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ mask[i & 3])
            .collect();
        (opcode, payload)
    }

    #[test]
    fn rfc6455_accept_vector_matches_spec() {
        assert_eq!(
            accept_key("dGhlIHNhbXBsZSBub25jZQ=="),
            "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
        );
    }

    #[test]
    fn websocket_handshake_ping_pong_fragment_and_partial_reads() {
        let nonce = [1_u8; 16];
        let key = base64_encode(&nonce);
        let accept = accept_key(&key);
        let mut wire = format!(
            "HTTP/1.1 101 Switching Protocols\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Accept: {accept}\r\n\r\n"
        )
        .into_bytes();
        wire.extend_from_slice(&server_frame(true, 0x9, b"ping!"));
        wire.extend_from_slice(&server_frame(false, 0x2, b"hel"));
        wire.extend_from_slice(&server_frame(true, 0x0, b"lo"));
        let big = vec![0x42_u8; 300];
        wire.extend_from_slice(&server_frame(true, 0x2, &big));
        wire.extend_from_slice(&server_frame(true, 0x8, &[]));

        let pipe = MockPipe {
            rx: Cursor::new(wire),
            tx: Vec::new(),
            chunk_limit: Some(3),
            inject_would_block_once: false,
        };
        let mut ws = WsStream::connect(
            pipe,
            "server.felixco.com",
            443,
            "/game",
            nonce,
            Instant::now() + std::time::Duration::from_secs(5),
            || Ok(()),
        )
        .unwrap();

        let req_text = std::str::from_utf8(&ws.get_ref().tx).unwrap();
        assert!(req_text.starts_with("GET /game HTTP/1.1\r\nHost: server.felixco.com\r\n"));
        ws.inner.tx.clear();

        ws.inner.inject_would_block_once = true;
        let err = ws.read(&mut [0_u8; 5]).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::WouldBlock);

        let mut received = Vec::new();
        ws.read_to_end(&mut received).unwrap();
        let mut expected = b"hello".to_vec();
        expected.extend_from_slice(&big);
        assert_eq!(received, expected);

        // Verify automatic masked Pong and Close reply were sent.
        let sent = &ws.get_ref().tx;
        let (op1, p1) = unmask_client_frame(sent);
        assert_eq!(op1, 0xA);
        assert_eq!(p1, b"ping!");
    }

    #[test]
    fn websocket_rejects_masked_server_frame_and_bad_accept() {
        let nonce = [2_u8; 16];
        let bad = MockPipe {
            rx: Cursor::new(
                b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: wrong\r\n\r\n".to_vec(),
            ),
            ..Default::default()
        };
        assert!(
            WsStream::connect(
                bad,
                "127.0.0.1",
                5816,
                "/",
                nonce,
                Instant::now() + std::time::Duration::from_secs(5),
                || Ok(())
            )
            .is_err()
        );

        let key = base64_encode(&nonce);
        let accept = accept_key(&key);
        let mut masked_server = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
        )
        .into_bytes();
        masked_server.extend_from_slice(&[0x82, 0x81, 0, 0, 0, 0, 0x41]);
        let mut ws = WsStream::connect(
            MockPipe {
                rx: Cursor::new(masked_server),
                ..Default::default()
            },
            "127.0.0.1",
            5816,
            "/",
            nonce,
            Instant::now() + std::time::Duration::from_secs(5),
            || Ok(()),
        )
        .unwrap();
        assert_eq!(
            ws.read(&mut [0_u8; 8]).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
    }
}
