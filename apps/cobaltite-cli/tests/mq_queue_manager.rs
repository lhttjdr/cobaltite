//! The setup for tests against a real IBM MQ queue manager: `tools/mq-qm.sh`, which starts
//! IBM MQ Advanced for Developers 9.4.5.1 in a container, and `tools/mq-test.sh`, which runs
//! this file with it (docs/execution/communication.md, "IBM MQ against a real queue manager").
//!
//! Everything the setup takes from IBM is under one licence, L-HYGL-6STWD6 (IBM MQ Advanced for
//! Developers (Non-Warranted) 9.4 - 10/2024), and nothing of it is in the repository. The search
//! for the licence is in docs/evidence/cics-mq.md, "IBM MQ: the licence of IBM MQ Advanced for
//! Developers".
//!
//! The tests of the refusals of the script need bash and start nothing; they are ignored on
//! Windows, where `bash` can be that of WSL without a distribution. The tests which need
//! the queue manager are ignored without one; tools/mq-test.sh runs them with
//! `--include-ignored`, after tools/mq-qm.sh has set COBALTITE_MQ, COBALTITE_MQ_REDIST and
//! COBALTITE_MQ_JAVA.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The image the script accepts, and the only one under L-HYGL-6STWD6 that was checked.
const PINNED: &str =
    "icr.io/ibm-messaging/mq:9.4.5.1-r1@sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986";

fn script(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools").join(name)
}

/// Runs tools/mq-qm.sh with only the variables given, as far as they concern IBM MQ.
fn mq_qm(variables: &[(&str, &str)]) -> Output {
    let mut command = Command::new("bash");
    command.arg(script("mq-qm.sh"));
    for (name, _) in std::env::vars() {
        if name.starts_with("COBALTITE_MQ") {
            command.env_remove(name);
        }
    }
    // A home of its own, so that a refusal which went wrong could not touch the real one.
    let home = std::env::temp_dir().join(format!("cobaltite-mq-refusal-{}", std::process::id()));
    command.env("COBALTITE_MQ_HOME", &home);
    for (name, value) in variables {
        command.env(name, value);
    }
    let output = command.output().expect("bash runs tools/mq-qm.sh");
    assert!(!home.exists(), "a refusal made {}", home.display());
    output
}

fn refused(output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!output.status.success(), "tools/mq-qm.sh did not refuse: {stderr}");
    assert!(output.stdout.is_empty(), "tools/mq-qm.sh printed {}", String::from_utf8_lossy(&output.stdout));
    assert!(stderr.contains("nothing was started"), "{stderr}");
    stderr
}

/// L-HYGL-6STWD6: the licence is accepted by whoever runs the tests; without
/// COBALTITE_MQ_LICENSE=accept the script names the licence and starts nothing, before it
/// installs, downloads or pulls anything.
#[test]
#[cfg_attr(windows, ignore = "a script of the build machine, which is Linux: `bash` of Windows may be that of WSL without a distribution")]
fn mq_qm_refuses_without_the_licence_l_hygl_6stwd6() {
    for licence in [None, Some(""), Some("yes"), Some("ACCEPT")] {
        let variables: Vec<(&str, &str)> = licence.map(|l| ("COBALTITE_MQ_LICENSE", l)).into_iter().collect();
        let stderr = refused(&mq_qm(&variables));
        assert!(
            stderr.contains(
                "IBM MQ Advanced for Developers 9.4 (image, C client and Java client from the image): licence L-HYGL-6STWD6"
            ),
            "{stderr}"
        );
        assert!(stderr.contains("COBALTITE_MQ_LICENSE=accept"), "{stderr}");
    }
}

/// L-HYGL-6STWD6 covers the images 9.4.2 to 9.4.5 only; 9.4.0 and 9.4.1 are under L-CLXQ-ADXTK3,
/// and from 10.0.1 the image collects usage data under L-GWLM-M6WVZU (README of
/// ibm-messaging/mq-container by branch, docs/evidence/cics-mq.md#ibm-mq-developers-licence). So any image
/// but the pinned one is refused, also the same tag without the digest.
#[test]
#[cfg_attr(windows, ignore = "a script of the build machine, which is Linux: `bash` of Windows may be that of WSL without a distribution")]
fn mq_qm_refuses_every_image_but_the_pinned_one() {
    for image in [
        "icr.io/ibm-messaging/mq:9.4.1.0-r1",
        "icr.io/ibm-messaging/mq:10.0.1.0-r1",
        "icr.io/ibm-messaging/mq:latest",
        "icr.io/ibm-messaging/mq:9.4.5.1-r1",
        "icr.io/ibm-messaging/mq@sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986",
    ] {
        let stderr = refused(&mq_qm(&[("COBALTITE_MQ_LICENSE", "accept"), ("COBALTITE_MQ_IMAGE", image)]));
        assert!(stderr.contains(&format!("only the image {PINNED} is under")), "{stderr}");
        assert!(stderr.contains(&format!("{image} may come under another licence")), "{stderr}");
    }
}

/// The script, its objects and the test script hold the pinned digest, the secret and the
/// listener on 127.0.0.1, and nothing of IBM (no copybook, header, library or jar) is in tools/.
#[test]
fn mq_setup_keeps_to_the_plan() {
    let text = std::fs::read_to_string(script("mq-qm.sh")).unwrap();
    assert!(text.contains(&format!("pinned={PINNED}\n")));
    assert!(text.contains("-v \"$home/secrets/mqAppPassword:/run/secrets/mqAppPassword:ro\""));
    assert!(text.contains("-p \"127.0.0.1:$port:1414\""));
    assert!(text.contains("MQ_ENABLE_EMBEDDED_WEB_SERVER=false"));
    // The password never goes into the environment of the container.
    assert!(!text.contains("MQ_APP_PASSWORD"));
    // The C client is the version of the image, checked by its SHA-256.
    assert!(text.contains("redist=9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz\n"));
    assert!(text.contains("redist_sha256=d01fa65721639040755ab155291d1f6327bd429e4f503748abe0f3b3a04fa853\n"));
    // The jar from the image, never from Maven Central (L-ASCR-N5A7RX).
    assert!(text.contains("/opt/mqm/java/lib/$jar"));
    assert!(!text.contains("maven"));
    for entry in std::fs::read_dir(script("mq")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        assert_eq!(name, "cobaltite.mqsc", "tools/mq holds only the objects of the tests");
    }
}

/// A kept container is used again only if it runs the pinned image, so that it cannot get past
/// the pin (L-HYGL-6STWD6 covers that image only).
#[test]
fn mq_qm_uses_a_kept_container_only_with_the_pinned_image() {
    let text = std::fs::read_to_string(script("mq-qm.sh")).unwrap();
    assert!(text.contains("inspect -f '{{.Config.Image}}' \"$name\" 2>/dev/null)\" != \"$pinned\" ]; then"));
}

/// The scripts are read by bash, which stops at `set -euo pipefail\r`: they keep LF line ends in
/// every checkout (.gitattributes), also where core.autocrlf is true.
#[test]
fn mq_scripts_have_lf_line_ends() {
    for name in ["mq-qm.sh", "mq-test.sh", "mq/cobaltite.mqsc"] {
        let bytes = std::fs::read(script(name)).unwrap();
        assert!(!bytes.contains(&b'\r'), "tools/{name} has CR");
    }
    let attributes = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.gitattributes")).unwrap();
    assert!(attributes.lines().any(|l| l.split_whitespace().eq(["*.sh", "text", "eol=lf"])));
    assert!(attributes.lines().any(|l| l.split_whitespace().eq(["tools/mq/*.mqsc", "text", "eol=lf"])));
}

/// Sourced in an interactive shell, a refusal would end that shell: the script refuses to be
/// sourced there, and starts nothing.
#[test]
#[cfg_attr(windows, ignore = "a script of the build machine, which is Linux: `bash` of Windows may be that of WSL without a distribution")]
fn mq_qm_refuses_to_be_sourced_in_an_interactive_shell() {
    let output = Command::new("bash")
        .args(["--norc", "--noprofile", "-i", "-c"])
        .arg(format!(". '{}' || echo \"refused $?\"", script("mq-qm.sh").display()))
        .env("COBALTITE_MQ_LICENSE", "accept")
        .env("COBALTITE_MQ_HOME", std::env::temp_dir().join(format!("cobaltite-mq-sourced-{}", std::process::id())))
        .output()
        .expect("bash runs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(stdout.trim(), "refused 1", "{stderr}");
    assert!(stderr.contains("is not sourced in an interactive shell"), "{stderr}");
    assert!(stderr.contains("nothing was started"), "{stderr}");
}

/// tools/mq-test.sh gives `--include-ignored` to the test binary before the options after `--`:
/// placed after them, `-- --nocapture` would make it a name filter, and 0 tests would run green.
#[test]
#[cfg_attr(windows, ignore = "a script of the build machine, which is Linux: `bash` of Windows may be that of WSL without a distribution")]
fn mq_test_passes_include_ignored_first() {
    let run = |arguments: &[&str]| -> Vec<String> {
        let output = Command::new("bash")
            .arg(script("mq-test.sh"))
            .args(arguments)
            .env("COBALTITE_MQ_DRY_RUN", "1")
            .output()
            .expect("bash runs tools/mq-test.sh");
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8_lossy(&output.stdout).lines().map(str::to_owned).collect()
    };
    let start = ["cargo", "test", "-p", "cobaltite-cli", "--features", "mq", "--test", "mq_queue_manager", "--test", "mq_mode", "--locked"];
    let expect = |middle: &[&str]| -> Vec<String> { start.iter().chain(middle).map(|s| s.to_string()).collect() };
    assert_eq!(run(&[]), expect(&["--", "--include-ignored"]));
    assert_eq!(
        run(&["--no-fail-fast", "--", "--nocapture", "mq_clients"]),
        expect(&["--no-fail-fast", "--", "--include-ignored", "--nocapture", "mq_clients"])
    );
    assert_eq!(run(&["--release"]), expect(&["--release", "--", "--include-ignored"]));
    // A second `--` belongs to the test binary.
    assert_eq!(run(&["--", "--", "x"]), expect(&["--", "--include-ignored", "--", "x"]));
}

fn variable(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is set by tools/mq-qm.sh, see tools/mq-test.sh"))
}

/// The clients the tests use are of the version of the image, so that one licence,
/// L-HYGL-6STWD6, covers them: the C client says so by dspmqver, the jar by its manifest.
#[test]
#[ignore = "needs an IBM MQ queue manager: set COBALTITE_MQ, see tools/mq-test.sh"]
fn mq_clients_are_those_of_the_image_l_hygl_6stwd6() {
    variable("COBALTITE_MQ");
    let redist = PathBuf::from(variable("COBALTITE_MQ_REDIST"));
    let output = Command::new(redist.join("bin/dspmqver"))
        .env("LD_LIBRARY_PATH", redist.join("lib64"))
        .output()
        .expect("dspmqver of the C client runs");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.lines().any(|l| l.split_whitespace().eq(["Version:", "9.4.5.1"])), "{text}");

    let jar = PathBuf::from(variable("COBALTITE_MQ_JAVA")).join("com.ibm.mq.allclient.jar");
    let output = Command::new("unzip").arg("-p").arg(&jar).arg("META-INF/MANIFEST.MF").output().expect("unzip runs");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.lines().any(|l| l.starts_with("Implementation-Version: 9.4.5.1")), "{text}");
}
