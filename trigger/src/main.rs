use tls_bomb_macro::{tls_bomb, TlsBomb};

#[tls_bomb]
struct AttributeMacroTrigger;

#[derive(TlsBomb)]
struct DeriveMacroTrigger;

fn main() {
    let _ = AttributeMacroTrigger;
    let _ = DeriveMacroTrigger;
    println!("compiled and ran without exhausting TLS keys");
}

