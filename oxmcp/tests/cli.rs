// Modified in OxMCP.
use std::process::Command;

#[test]
fn version_flag_prints_the_package_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_oxmcp"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("{}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
#[cfg(target_os = "linux")]
fn mount_help_exits_successfully() {
    for flag in ["--help", "-h"] {
        let output = Command::new(env!("CARGO_BIN_EXE_oxmcp"))
            .args(["mount", flag])
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(
            String::from_utf8(output.stdout).unwrap().starts_with(
                "oxmcp mount [--policy-command PROGRAM] [--policy-timeout SECONDS] [--request-timeout SECONDS] SERVER_URI MOUNTPOINT"
            )
        );
    }
}
