use pipeline::compiler::Compiler;
use source::{FileSystemSourceProvider, SourceMap};

pub fn run_cli() -> Result<(), Box<dyn std::error::Error>> {
    let args = vec!["main"];
    let mut sources = SourceMap::new();

    let fssp = FileSystemSourceProvider::new("./examples/");

    let roots = args
        .into_iter()
        .map(|name| sources.load_root(&fssp, name.to_string()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| std::io::Error::other(format!("{:?}", e)))?;

    dbg!(&sources);

    let mut compiler = Compiler::new();
    let _ = compiler.compile(fssp, &mut sources, &roots);

    Ok(())
}
