//! Injects into a real Mono runtime hosted outside the game.
//! Skipped (with a message) when the game is not installed.
use injector::{inject, InjectError, Request};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

fn game() -> Option<PathBuf> {
    let dir = std::env::var("GORILLA_TAG_DIR").unwrap_or_else(|_| {
        r"C:\Program Files\Meta Horizon\Software\Software\another-axiom-gorilla-tag".into()
    });
    let dir = PathBuf::from(dir);
    dir.join("MonoBleedingEdge").exists().then_some(dir)
}

struct Host(Child);
impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn request<'a>(pid: u32, dll: &'a [u8], class: &'a str, method: &'a str) -> Request<'a> {
    Request { pid, dll, image_name: "InjectProbe", namespace: "InjectProbe", class, method }
}

#[test]
fn injects_into_real_mono() {
    let Some(game) = game() else {
        eprintln!("SKIPPED: game not installed");
        return;
    };
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/probe/probe.csproj");
    let out = tmp.join("probe-out");
    let built = out.join("InjectProbe.dll");
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let newest_source = modified(&project).max(modified(&project.with_file_name("Probe.cs")));
    // Building takes most of the test's time, so skip it while the output is current.
    if modified(&built) < newest_source {
        let status = Command::new("dotnet")
            .arg("build").arg(&project)
            .args(["-c", "Release", "-v", "q", "--nologo", "-o"]).arg(&out)
            .arg(format!("-p:BaseIntermediateOutputPath={}/", tmp.join("probe-obj").display()).replace('\\', "/"))
            .status().unwrap();
        assert!(status.success());
    }
    let dll = std::fs::read(&built).unwrap();

    let marker = tmp.join("probe.txt");
    let _ = std::fs::remove_file(&marker);
    let host = tmp.parent().unwrap().join("debug/examples/mono_host.exe");
    let mut host = Host(
        Command::new(host).arg(&game).env("QUIET_PROBE", &marker)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap(),
    );
    let pid = host.0.id();
    let mut line = String::new();
    BufReader::new(host.0.stdout.take().unwrap()).read_line(&mut line).unwrap();
    assert_eq!(line.trim(), "ready");

    let found = injector::scan().unwrap().mono.into_iter().find(|p| p.pid == pid).expect("detected");
    assert!(found.is_64bit && !found.can_inject(), "only the game may be injected from the UI");

    inject(&request(pid, &dll, "Entry", "Load"), |l| println!("{l}")).unwrap();
    inject(&request(pid, &dll, "Entry", "Load"), |_| {}).unwrap();
    let text = std::fs::read_to_string(&marker).unwrap();
    println!("marker: {text}");
    assert_eq!(text.matches("call").count(), 2);

    match inject(&request(pid, &dll, "Entry", "Fail"), |_| {}) {
        Err(InjectError::Exception(m)) => assert!(m.contains("probe failure"), "{m}"),
        other => panic!("expected an exception, got {other:?}"),
    }
    match inject(&request(pid, &dll, "Nope", "Load"), |_| {}) {
        Err(InjectError::Step { step, .. }) => assert_eq!(step, "find class"),
        other => panic!("expected a step error, got {other:?}"),
    }
    // Mono caches images by name, so the bad file needs a name of its own.
    match inject(&Request { image_name: "Broken", ..request(pid, b"not a dll", "Entry", "Load") }, |_| {}) {
        Err(InjectError::Step { step, status }) => assert!(step == "open image" && status != 0),
        other => panic!("expected a step error, got {other:?}"),
    }
    assert!(host.0.try_wait().unwrap().is_none(), "host must survive every case");
}
