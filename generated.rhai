// Runs after files are rendered.
file::rename("LICENSE.generated", "LICENSE");
file::delete("LICENSING.md");
file::rename("LICENSING.generated.md", "LICENSING.md");
file::delete("generated.rhai");
