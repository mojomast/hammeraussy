use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn help_mentions_hydraulic_transient_triage() {
    let mut cmd = Command::cargo_bin("hammera").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(contains("hydraulic-transient triage"));
}

#[test]
fn default_demo_reports_water_hammer() {
    let mut cmd = Command::cargo_bin("hammera").unwrap();
    cmd.assert()
        .success()
        .stdout(contains("Mechanism: water hammer"))
        .stdout(contains("Risk score"));
}

#[test]
fn hot_tick_markdown_reports_thermal_expansion() {
    let mut cmd = Command::cargo_bin("hammera").unwrap();
    cmd.args([
        "--fixture",
        "water-heater",
        "--timing",
        "hot",
        "--sound",
        "tick",
        "--markdown",
    ])
    .assert()
    .success()
    .stdout(contains("thermal expansion tick"))
    .stdout(contains("What not to do"));
}

#[test]
fn high_pressure_csv_contains_pressure_suspicion() {
    let mut cmd = Command::cargo_bin("hammera").unwrap();
    cmd.args([
        "--fixture",
        "faucet",
        "--timing",
        "random",
        "--sound",
        "hum",
        "--pressure",
        "92",
        "--csv",
    ])
    .assert()
    .success()
    .stdout(contains("high static pressure suspicion"))
    .stdout(contains("92 psi"));
}
