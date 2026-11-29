use pipeline::{compiler::Compiler, file_system::SystemFileProvider};
use source::{loader::SourceLoader, map::SourceMap};

pub fn run_cli() -> Result<(), Box<dyn std::error::Error>> {
    let args = vec!["examples/main.ae"];

    let mut sources = SourceMap::new();
    let mut loader = SourceLoader {
        provider: SystemFileProvider { root: todo!() },
        resolver: todo!(),
    };
    

    let roots = vec![];

    let mut compiler = Compiler::new();
    let _ = compiler.compile(&mut sources, &roots);

    Ok(())
}
