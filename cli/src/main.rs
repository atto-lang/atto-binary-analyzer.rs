mod input;
use std::process::ExitCode;

fn run(_input: &str, args: &[String]) -> Result<String, String> {
    use object::{Object, ObjectSection};
    let [path] = args else {
        return Err("usage: atto-binary-analyzer OBJECT".into());
    };
    let bytes = input::bytes(
        input::open_file(path).map_err(|e| e.to_string())?,
        16 * 1024 * 1024,
    )
    .map_err(|e| format!("{path}: {e}"))?;
    let file = object::File::parse(bytes.as_slice()).map_err(|e| e.to_string())?;
    let mut out = format!("{:?} {:?}\n", file.format(), file.architecture());
    for section in file.sections() {
        let name = section.name().map_err(|e| e.to_string())?;
        if !name.is_empty() {
            out.push_str(&format!("{name} {}\n", section.size()))
        }
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let result = run("", &args);
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run("", &[concat!(env!("CARGO_MANIFEST_DIR"), "/../examples/minimal.elf").to_owned()]).unwrap(),
            "Elf X86_64\n.shstrtab 17\n.text 1\n"
        );
    }
}
