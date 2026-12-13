#[cfg(feature = "research")]
fn main() -> Result<(), serde_json::Error> {
    println!(
        "{}",
        serde_json::to_string_pretty(&flexion::derivation::demo())?
    );
    Ok(())
}

#[cfg(not(feature = "research"))]
fn main() {
    eprintln!("Enable the flexion research feature to run this example.");
}
