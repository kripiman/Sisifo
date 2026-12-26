use std::fs;

// El shell usa la misma paleta y la misma marca que la SPA: se copian en cada build para que no diverjan.
const TOKENS: &str = "../../web/src/tokens.css";
const ARTE: &str = "../../web/src/lib/assets";
const MARCA: [&str; 13] = [
    "logotipo-letras.svg",
    "logotipo-tilde.svg",
    "sisifo.css",
    "sisifo-ladera-claro.webp",
    "sisifo-ladera-oscuro.webp",
    "sisifo-bola-papel.webp",
    "sisifo-bola-claro.webp",
    "sisifo-bola-oscuro.webp",
    "sisifo-sombra.webp",
    "sisifo-paso-papel.webp",
    "sisifo-paso-claro.webp",
    "sisifo-paso-oscuro.webp",
    "sisifo-corbata.webp",
];

fn main() {
    println!("cargo:rerun-if-changed={TOKENS}");
    fs::copy(TOKENS, "shell/tokens.css").expect("copiar web/src/tokens.css a shell/tokens.css");
    fs::create_dir_all("shell/marca").expect("crear shell/marca");
    for archivo in MARCA {
        let origen = format!("{ARTE}/{archivo}");
        println!("cargo:rerun-if-changed={origen}");
        fs::copy(&origen, format!("shell/marca/{archivo}")).expect("copiar la marca al shell");
    }
    tauri_build::build();
}
