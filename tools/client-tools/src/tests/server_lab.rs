use super::*;
#[test]
fn lab_catalog_preserves_hierarchy_and_art_while_confining_endpoints() {
    let input=b"[Header]\r\nGroupAmount=2\r\nGroup1=One.swf\r\nGroup2=Two.swf\r\n[Group1]\r\nServerAmount=2\r\nServer1=First\r\nServerName1=First\r\nIp1=192.0.2.1\r\nPort1=9958\r\nPic1=server1.swf\r\nServer2=Second\r\nServerName2=Second\r\nIp2=192.0.2.2\r\nPort2=9958\r\n[Group2]\r\nServerAmount=1\r\nServer1=Third\r\nServerName1=Third\r\nIp1=192.0.2.3\r\nPort1=9958\r\n";
    let (output, inventory) = lab_server_list(input, std::net::Ipv4Addr::LOCALHOST).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("GroupAmount=2\r\nGroup1=One.swf\r\nGroup2=Two.swf"));
    assert!(text.contains("ServerAmount=2"));
    assert!(text.contains("Pic1=server1.swf"));
    assert!(text.contains("Server2=Second"));
    assert!(text.contains("Server1=Third"));
    assert_eq!(text.matches("127.0.0.1").count(), 3);
    assert!(!text.contains("192.0.2."));
    assert_eq!(inventory["groups"].as_array().unwrap().len(), 2);
    assert_eq!(inventory["original_client_loopback_rejected"], true);
    let (private, inventory) = lab_server_list(input, "10.50.65.2".parse().unwrap()).unwrap();
    assert_eq!(
        String::from_utf8(private)
            .unwrap()
            .matches("10.50.65.2")
            .count(),
        3
    );
    assert_eq!(
        inventory["all_declared_endpoints_redirected_to_loopback"],
        false
    );
    assert!(lab_server_list(b"[Header]\nGroupAmount=2\n", std::net::Ipv4Addr::LOCALHOST).is_err());
}
#[test]
fn interactive_client_endpoint_is_explicit_and_private() {
    assert!(client_address(None).unwrap().is_loopback());
    for address in ["10.50.65.2", "172.16.0.2", "192.168.65.2"] {
        assert!(
            client_address(Some(&OsString::from(address)))
                .unwrap()
                .is_private()
        );
    }
    for address in [
        "127.0.0.1",
        "127.2.3.4",
        "8.8.8.8",
        "0.0.0.0",
        "255.255.255.255",
        "::1",
        "invalid",
    ] {
        assert!(client_address(Some(&OsString::from(address))).is_err());
    }
}
#[test]
fn ini_rewrite_preserves_legacy_bytes_and_requires_unique_keys() {
    let input = b";\xff\xfe legacy\r\n[Database]\r\nDB_IP =old\r\nOther=unchanged\r\n";
    let expected = b";\xff\xfe legacy\r\n[Database]\r\nDB_IP =127.0.0.1\r\nOther=unchanged\r\n";
    assert_eq!(
        patch_ini(input, &[("Database", "DB_IP", "127.0.0.1")]).unwrap(),
        expected
    );
    assert!(patch_ini(input, &[("Missing", "DB_IP", "127.0.0.1")]).is_err());
    assert!(patch_ini(b"[D]\nx=1\nx=2\n", &[("D", "x", "3")]).is_err());
}
#[test]
fn malformed_pe_headers_are_rejected_without_panicking() {
    for bytes in [vec![], b"MZ".to_vec(), vec![0; 64]] {
        assert!(pe_identity(&bytes).is_err());
    }
    let mut bytes = vec![0; 64];
    bytes[..2].copy_from_slice(b"MZ");
    bytes[60..].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(pe_identity(&bytes).is_err());
}
