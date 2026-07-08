use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=TLS_BOMB_KEYS");

    let keys = env::var("TLS_BOMB_KEYS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(300);

    let mut code = String::new();
    code.push_str("use std::cell::Cell;\n\n");
    code.push_str("pub(crate) fn touch_all() -> usize {\n");
    code.push_str("    let mut acc = 0usize;\n");
    code.push_str("    std::thread_local! {\n");

    for index in 0..keys {
        code.push_str(&format!(
            "        static TLS_SLOT_{index:04}: Cell<usize> = const {{ Cell::new(0) }};\n"
        ));
    }

    code.push_str("    }\n\n");

    for index in 0..keys {
        code.push_str(&format!("    TLS_SLOT_{index:04}.with(|slot| {{\n"));
        code.push_str("        let next = slot.get().wrapping_add(1);\n");
        code.push_str("        slot.set(next);\n");
        code.push_str(&format!("        acc ^= next.wrapping_add({index});\n"));
        code.push_str("    });\n");
    }

    code.push_str("    acc\n");
    code.push_str("}\n");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    fs::write(out_dir.join("slots.rs"), code).expect("write generated TLS slot source");
}
