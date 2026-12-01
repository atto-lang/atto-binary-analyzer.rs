use std::io::{self, Read};
use std::process::ExitCode;

fn run(_input: &str, args: &[String]) -> Result<String, String> {
    use object::{Object, ObjectSection};
    let [path] = args else {
        return Err("usage: atto-binary-analyzer OBJECT".into());
    };
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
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
            run("", &["examples/minimal.elf".to_owned()]).unwrap(),
            "Elf X86_64\n.shstrtab 17\n.text 1\n"
        );
    }
}
