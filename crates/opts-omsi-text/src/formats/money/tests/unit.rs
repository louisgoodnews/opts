//! Unit tests of `opts-omsi-text/src/formats/money/mod.rs`.

use super::*;

#[test]
fn test_parse_dm_cfg() {
    let sample = r#"
[currency]
DM
2

[coin]
DM_muenzen_5Pf.o3d
0.05

[coin]
DM_muenzen_10Pf.o3d
0.1

[coin]
DM_muenzen_1DM.o3d
1

[bill]
DM_schein_5DM.o3d
5
"#;
    let system = parse_money(sample).unwrap();
    assert_eq!(system.currency.name, "DM");
    assert_eq!(system.currency.decimals, 2);
    assert_eq!(system.coins.len(), 3);
    assert_eq!(system.coins[0].mesh, "DM_muenzen_5Pf.o3d");
    assert_eq!(system.coins[0].value, 0.05);
    assert_eq!(system.coins[1].value, 0.1);
    assert_eq!(system.coins[2].value, 1.0);
    assert_eq!(system.bills.len(), 1);
    assert_eq!(system.bills[0].mesh, "DM_schein_5DM.o3d");
    assert_eq!(system.bills[0].value, 5.0);
}

#[test]
fn test_missing_currency_fails() {
    let sample = r#"
[coin]
coin.o3d
1.0
"#;
    assert_eq!(parse_money(sample), Err(MoneyParseError::MissingCurrency));
}

#[test]
fn test_insufficient_parameters_fails() {
    let sample = r#"
[currency]
Euro

[coin]
coin.o3d
"#;
    match parse_money(sample) {
        Err(MoneyParseError::MissingParameters { keyword, .. }) => {
            assert_eq!(keyword, "currency");
        }
        res => panic!("Expected MissingParameters, got: {:?}", res),
    }
}
