//! Runs the agent's C# pipe code in a separate process and talks to it.
use protocol::{Command, Envelope, Message, Weather};
use quiet_loader::ipc::{Event, Session};
use std::path::{Path, PathBuf};
use std::process::{Child, Command as Process};
use std::time::Duration;

struct Harness(Child);
impl Drop for Harness {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn next(session: &Session) -> Event {
    session.events.recv_timeout(Duration::from_secs(10)).expect("an event within 10 seconds")
}

fn expect_greeting(session: &Session) {
    assert!(matches!(next(session), Event::Connected));
    assert!(matches!(next(session), Event::Message(Message::Hello(_))));
}

#[test]
fn round_trip_reconnect_and_unload() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let exe = tmp.join("harness/PipeHarness.exe");
    let modified = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let sources = ["agent/Pipes.cs", "agent-tests/Program.cs", "agent-tests/PipeHarness.csproj"];
    if modified(&exe) < sources.iter().map(|s| modified(&root.join(s))).max().flatten() {
        let status = Process::new("dotnet")
            .arg("build").arg(root.join("agent-tests/PipeHarness.csproj"))
            .args(["-c", "Release", "-v", "q", "--nologo", "-o"]).arg(tmp.join("harness"))
            .arg(format!("-p:BaseIntermediateOutputPath={}/", tmp.join("harness-obj").display()).replace('\\', "/"))
            .status().unwrap();
        assert!(status.success());
    }
    let harness = Harness(Process::new(exe).spawn().unwrap());
    let pid = harness.0.id();

    let session = Session::start(pid, || {});
    expect_greeting(&session);
    let commands = [
        Command::SetFpsCap { value: Some(90) },
        Command::SetFpsCap { value: None },
        Command::SetRenderScale { value: Some(1.25) },
        Command::SetQuality { value: Some(1) },
        Command::SetTime { value: Some(3) },
        Command::SetWeather { value: Weather::Rain },
        Command::JoinRoom { code: "ABC123".into() },
        Command::LeaveRoom,
        Command::SetMute { actor: 2, value: true },
        Command::SetVolume { actor: 2, value: 0.5 },
    ];
    for (id, command) in commands.into_iter().enumerate() {
        let sent = Envelope { id: id as u64, command };
        assert!(session.send(&sent));
        match next(&session) {
            Event::Message(Message::Log { message, .. }) => {
                assert_eq!(serde_json::from_str::<Envelope>(&message).unwrap(), sent)
            }
            other => panic!("expected an echo, got {other:?}"),
        }
    }
    // Larger than the pipe buffer, to exercise split reads and writes.
    let long = Envelope { id: 99, command: Command::JoinRoom { code: "X".repeat(50_000) } };
    session.send(&long);
    assert!(matches!(next(&session), Event::Message(Message::Log { message, .. }) if message.len() > 50_000));

    drop(session); // the app closes...
    let session = Session::start(pid, || {}); // ...and opens again
    expect_greeting(&session);

    assert!(session.send(&Envelope { id: 100, command: Command::Unload }));
    assert!(matches!(next(&session), Event::Message(Message::Log { .. })));
    assert!(matches!(next(&session), Event::Message(Message::Bye)));
    assert!(matches!(next(&session), Event::Disconnected));
    assert!(!session.send(&Envelope { id: 101, command: Command::LeaveRoom }));
}
