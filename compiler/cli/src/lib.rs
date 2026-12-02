use std::path::PathBuf;

use pipeline::compiler::Compiler;
use source::{loader::SourceLoader, map::SourceMap};
use syntax::general::module::{ModuleResolver, file_system::SystemFileProvider};

pub fn run_cli() -> Result<(), Box<dyn std::error::Error>> {
    let args = vec!["main.ae"];

    let mut sources = SourceMap::new();
    let mut loader = SourceLoader {
        provider: SystemFileProvider {
            base: PathBuf::from("./examples/"),
        },
        resolver: ModuleResolver::default(),
    };
    let mut roots = vec![];

    for a in args {
        roots.push(loader.load_root(&mut sources, a).unwrap())
    }

    dbg!(&sources);

    let mut compiler = Compiler::new();
    let _ = compiler.compile(&mut sources, &roots);

    Ok(())
}
