use super::*;
#[test]
fn native_english_fields_use_session_values_and_minimum_widths() {
    let date = Calendar {
        year: 1969,
        month: 12,
        day: 31,
        hour: 16,
        minute: 42,
        second: 0,
        weekday: 3,
    };
    assert_eq!(
        line("Lab5065", Some([422, 370]), Some(47), Some(20), Some(date)),
        "[Lab5065] (422,370) Ping: 0047; Fps: 20; 12/31/1969 Wednesday 16:42"
    );
    assert!(
        line("Other", Some([4, 9]), Some(12345), Some(144), None)
            .starts_with("[Other] (004,009) Ping: 12345; Fps: 144;")
    );
    assert_eq!(
        line("Offline", None, None, None, None),
        "[Offline] (---,---) Ping: ----; Fps: --; --/--/---- --- --:--"
    );
}
