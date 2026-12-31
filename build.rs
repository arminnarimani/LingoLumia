fn main() {
    println!("cargo:rerun-if-changed=assets/LingoLumia.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winres::WindowsResource::new();
        resource
            .set_icon("assets/LingoLumia.ico")
            .set("FileDescription", "LingoLumia English-Persian Translator")
            .set("ProductName", "LingoLumia")
            .set("CompanyName", "Armin Narimani")
            .set("LegalCopyright", "Copyright (C) Armin Narimani");
        resource.compile().expect("could not embed the LingoLumia icon and version information");
    }
}
