use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("kettle_crisp")
        .unwrap()
        .assert()
        .success();
}