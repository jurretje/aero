use pipeline::Compiler;
use source::map::SourceMap;

pub fn run_cli() -> Result<(), Box<dyn std::error::Error>> {
    let args = vec!["examples/main.ae"];

    let mut sources = SourceMap::new();

    let roots = vec![];

    let mut compiler = Compiler::new();
    let _ = compiler.compile(&mut sources, &roots);

    Ok(())
}
