// Incorpora l'icona di Windows (assets/icon.o) nell'eseguibile, se presente.
// L'oggetto risorsa si rigenera con: windres -O coff -i resource.rc -o assets/icon.o
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.o");
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".into());
    let obj = format!("{}/assets/icon.o", manifest);
    if std::path::Path::new(&obj).exists() {
        println!("cargo:rustc-link-arg={}", obj);
    }
}
