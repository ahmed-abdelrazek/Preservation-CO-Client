#[test]
fn balances_prices_and_unknown_values_keep_their_value() {
    for (value, want) in [
        ("0", "0"),
        ("999", "999"),
        ("1000", "1,000"),
        ("4994918", "4,994,918"),
        ("18446744073709551615", "18,446,744,073,709,551,615"),
        ("--", "--"),
        ("", ""),
    ] {
        assert_eq!(super::text(value), want);
    }
}
