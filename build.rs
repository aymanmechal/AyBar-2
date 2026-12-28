//! Icône et fiche du programme (nom, version).
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("assets/icon.ico").set("FileDescription", "AyBar").set("ProductName", "AyBar 2").set("LegalCopyright", "Ayman Mechal, licence MIT").set_language(0x040c);
    r.compile().expect("icône du programme");
}
