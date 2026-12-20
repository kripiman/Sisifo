use std::fs;

// El shell usa la misma paleta que la SPA: se copia en cada build para que no diverjan.
const TOKENS: &str = "../../web/src/tokens.css";

fn main() {
    println!("cargo:rerun-if-changed={TOKENS}");
    fs::copy(TOKENS, "shell/tokens.css").expect("copiar web/src/tokens.css a shell/tokens.css");
    tauri_build::build();
}
