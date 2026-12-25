// Runs after the files are rendered: swaps the kit's build pipeline for the standard tools.
// The generated project gets its own licence, not the template's.
file::rename("LICENSE.generated", "LICENSE");
file::delete("LICENSING.md");
file::rename("LICENSING.generated.md", "LICENSING.md");
if !variable::get("include_xtask") {
    file::delete("crates/xtask");
    file::delete("Trunk.toml");
    file::rename("options/no-xtask/Trunk.toml", "Trunk.toml");
    file::delete("crates/egui-app/index.html");
    file::rename("options/no-xtask/index.html", "crates/egui-app/index.html");
    file::rename("options/no-xtask/_headers", "public/_headers");
    if variable::get("include_pwa") {
        file::rename("options/no-xtask/sw.js", "public/sw.js");
        // The app is the whole site.
        file::delete("public/manifest.json");
        file::rename("options/no-xtask/manifest.json", "public/manifest.json");
    }
    // `rename` makes no parent folders; the mobile option has `scripts` already.
    if variable::get("include_mobile") {
        file::rename("options/no-xtask/scripts/build.sh", "scripts/build.sh");
    } else {
        file::rename("options/no-xtask/scripts", "scripts");
    }
}
file::delete("options");
file::delete("generated.rhai");
