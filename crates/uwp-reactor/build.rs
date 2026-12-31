use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let metadata = manifest.join("metadata/winrt");
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    let projection = manifest.join("projection.txt");
    println!("cargo:rerun-if-changed={}", projection.display());

    let mut rdl_files = fs::read_dir(&metadata)
        .expect("read windows-rs WinRT metadata")
        .map(|entry| entry.expect("read metadata entry").path())
        .filter(|path| {
            path.extension().is_some_and(|extension| extension == "rdl")
                && path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("Windows.UI.Xaml"))
        })
        .collect::<Vec<_>>();
    rdl_files.sort();

    assert!(
        !rdl_files.is_empty(),
        "Windows.UI.Xaml RDL metadata is missing"
    );
    for path in &rdl_files {
        println!("cargo:rerun-if-changed={}", path.display());
    }

    let winmd = output.join("Windows.UI.Xaml.winmd");
    windows_rdl::Reader::new()
        .inputs(rdl_files)
        .reference_default()
        .output(&winmd)
        .write()
        .expect("compile Windows.UI.Xaml RDL metadata");

    let reactor = manifest.join("reactor.txt");
    println!("cargo:rerun-if-changed={}", reactor.display());
    let mut bindings = windows_bindgen::builder();
    bindings
        .input(&winmd)
        .input_default()
        .output(output.join("windows_ui_xaml.rs"))
        .dead_code()
        .filter_file(projection)
        .filter_file(reactor)
        .implement("Windows.UI.Xaml.IApplicationOverrides")
        .compose("Windows.UI.Xaml.Application");

    #[cfg(feature = "winui2")]
    {
        println!("cargo:rerun-if-env-changed=UWP_REACTOR_WINUI2_DIR");
        let package = env::var_os("UWP_REACTOR_WINUI2_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| manifest.join("../../.packages/Microsoft.UI.Xaml.2.8.7"));
        let mux = package.join("lib/uap10.0/Microsoft.UI.Xaml.winmd");
        let filter = manifest.join("winui2.txt");
        println!("cargo:rerun-if-changed={}", mux.display());
        println!("cargo:rerun-if-changed={}", filter.display());
        assert!(
            mux.is_file(),
            "winui2 requires Microsoft.UI.Xaml 2.8.7 at {}. Run `powershell.exe -NoProfile -File .\\scripts\\restore-winui2.ps1` from the repository root or set UWP_REACTOR_WINUI2_DIR to the extracted package directory.",
            mux.display()
        );
        // One projection gives both control families the same Windows.UI.Xaml
        // base types. Namespace modules keep their identically named classes apart.
        bindings
            .modules()
            .input(mux)
            .filter_file(filter)
            .implement("Windows.UI.Xaml.Markup.IXamlMetadataProvider");
    }
    bindings.write();
    #[cfg(feature = "winui2")]
    qualify_event_delegates(output.join("windows_ui_xaml.rs"));
}

// windows-bindgen 0.101.0's minimal event wrappers refer to a private
// FooEventHandlerBox even across namespace boundaries. Use the same delegate's
// generated constructor there. Keep the original visibility and dead-code lints.
#[cfg(feature = "winui2")]
fn qualify_event_delegates(path: PathBuf) {
    use syn::{Expr, Local, Pat, Type, spanned::Spanned, visit::Visit};

    #[derive(Default)]
    struct Delegates(Vec<(std::ops::Range<usize>, std::ops::Range<usize>, String)>);

    impl<'ast> Visit<'ast> for Delegates {
        fn visit_local(&mut self, local: &'ast Local) {
            if let Pat::Type(binding) = &local.pat
                && let Pat::Ident(name) = &*binding.pat
                && let Type::Path(ty) = &*binding.ty
                && ty.path.segments.len() > 1
                && ty
                    .path
                    .segments
                    .last()
                    .unwrap()
                    .ident
                    .to_string()
                    .ends_with("EventHandler")
                && let Some(init) = &local.init
                && matches!(&*init.expr, Expr::Block(_))
            {
                self.0.push((
                    init.expr.span().byte_range(),
                    ty.span().byte_range(),
                    name.ident.to_string(),
                ));
            }
        }
    }

    let mut source = fs::read_to_string(&path).unwrap();
    let mut delegates = Delegates::default();
    delegates.visit_file(&syn::parse_file(&source).expect("parse WinUI projection"));
    for (init, ty, name) in delegates.0.into_iter().rev() {
        let constructor = format!("<{}>::new({name})", &source[ty]);
        source.replace_range(init, &constructor);
    }
    fs::write(path, source).unwrap();
}
