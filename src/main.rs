use clap::Parser;
use std::fs;
use std::path::Path;
use std::io::Write;

/// Simple program to create a PIO library
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the PIO library
    #[arg(short, long)]
    name: String,
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();
    let words: Vec<&str> = args.name.split(' ').collect();
    let mut macro_str = words
        .iter()
        .map(|w| w.to_uppercase())
        .collect::<Vec<_>>()
        .join("_");

    macro_str.push_str("_H");
    
    let folder_name = words
        .iter()
        .map(|w| w.to_lowercase())
        .collect::<Vec<_>>()
        .join("-");
    
    let lib_name = format!("{}.h", folder_name);
    let cpp_name = format!("{}.cpp", folder_name);

    let folder_path = Path::new(&folder_name);
    let lib_path = folder_path.join(&lib_name);
    let cpp_path = folder_path.join(&cpp_name);

    // Create lib directory with files inside
    fs::create_dir(folder_path)?;
    let mut lib_file = fs::File::create(lib_path)?;
    let mut cpp_file = fs::File::create(cpp_path)?;

    // Write in files
    writeln!(cpp_file, "#include <{}>", lib_name)?;
    writeln!(lib_file, "#ifndef {}", macro_str)?;
    writeln!(lib_file, "#define {}", macro_str)?;
    writeln!(lib_file)?;
    writeln!(lib_file, "#endif // {}", macro_str)?;

    return Ok(());
}
