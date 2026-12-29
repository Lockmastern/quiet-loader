//! Builds the in-game agent and passes its path to the compiler for embedding.
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let agent = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../agent");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed={}", agent.display());
    println!("cargo:rerun-if-env-changed=GORILLA_TAG_DIR");
    // A click sound that is not in the repository, because it is somebody else's.
    let click = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/local/click.wav");
    println!("cargo:rerun-if-changed={}", click.display());
    std::fs::write(out.join("click.wav"), std::fs::read(click).unwrap_or_default()).unwrap();

    let obj = format!("-p:BaseIntermediateOutputPath={}/", out.join("agent-obj").display()).replace('\\', "/");
    let result = Command::new("dotnet")
        .arg("build")
        .arg(agent.join("QuietAgent.csproj"))
        .args(["-c", "Release", "-v", "q", "--nologo", "-o"])
        .arg(out.join("agent"))
        .arg(obj)
        .output()
        .expect("the .NET SDK (dotnet) is needed to build the agent");
    if !result.status.success() {
        panic!(
            "Agent build failed. If the game is installed elsewhere, set GORILLA_TAG_DIR.\n{}",
            String::from_utf8_lossy(&result.stdout)
        );
    }
    println!("cargo:rustc-env=QUIET_AGENT_DLL={}", out.join("agent/QuietAgent.dll").display());
}
