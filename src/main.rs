use clap::Parser;
use needletail::parse_fastx_reader;
use std::fs::File;
use std::io::{self, Cursor, Read};
use std::path::PathBuf;

#[derive(Parser)]
#[command(about = "Check if a FASTA/FASTQ file appears to contain paired reads")]
struct Args {
    /// Input FASTA/FASTQ file (use '-' for stdin)
    input: PathBuf,

    /// Number of reads to check (default: all reads)
    #[arg(short, long)]
    num_reads: Option<usize>,

    /// Print counts of paired and unpaired reads as JSON
    #[arg(short, long)]
    count: bool,
}

/// Strip trailing /1, /2, .1, .2 from a read name.
fn strip_pair_suffix(name: &str) -> &str {
    for suffix in &["/1", "/2", ".1", ".2"] {
        if let Some(stripped) = name.strip_suffix(suffix) {
            return stripped;
        }
    }
    name
}

/// Extract the read name: first whitespace-delimited token from the id.
fn extract_read_name(id: &str) -> &str {
    id.split_whitespace().next().unwrap_or(id)
}

fn collect_names(reader: Box<dyn Read + Send>, limit: Option<usize>) -> Vec<String> {
    let mut parser = parse_fastx_reader(reader).unwrap_or_else(|e| {
        eprintln!("Error parsing input: {}", e);
        std::process::exit(1);
    });

    let mut names = Vec::new();
    while let Some(result) = parser.next() {
        let record = result.unwrap_or_else(|e| {
            eprintln!("Error reading record: {}", e);
            std::process::exit(1);
        });
        let id = String::from_utf8_lossy(record.id());
        let name = extract_read_name(&id);
        names.push(strip_pair_suffix(name).to_owned());

        if let Some(n) = limit {
            if names.len() >= n {
                break;
            }
        }
    }
    names
}

fn main() {
    let args = Args::parse();

    let reader: Box<dyn Read + Send> = if args.input.as_os_str() == "-" {
        let mut buf = Vec::new();
        io::stdin()
            .lock()
            .read_to_end(&mut buf)
            .unwrap_or_else(|e| {
                eprintln!("Error reading stdin: {}", e);
                std::process::exit(1);
            });
        Box::new(Cursor::new(buf))
    } else {
        Box::new(File::open(&args.input).unwrap_or_else(|e| {
            eprintln!("Error opening {}: {}", args.input.display(), e);
            std::process::exit(1);
        }))
    };

    let names = collect_names(reader, args.num_reads);

    if args.count {
        let mut paired = 0usize;
        let mut unpaired = 0usize;
        let mut i = 0;
        while i + 1 < names.len() {
            if names[i] == names[i + 1] {
                paired += 2;
                i += 2;
            } else {
                unpaired += 1;
                i += 1;
            }
        }
        if i < names.len() {
            unpaired += 1;
        }
        println!("{{\"paired\":{},\"unpaired\":{}}}", paired, unpaired);
    } else {
        let is_paired = names.len() >= 2
            && names.len().is_multiple_of(2)
            && names.chunks(2).all(|pair| pair[0] == pair[1]);

        if is_paired {
            println!("paired");
        } else {
            println!("unpaired");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_pair_suffix_slash1() {
        assert_eq!(strip_pair_suffix("read1/1"), "read1");
    }

    #[test]
    fn test_strip_pair_suffix_slash2() {
        assert_eq!(strip_pair_suffix("read1/2"), "read1");
    }

    #[test]
    fn test_strip_pair_suffix_dot1() {
        assert_eq!(strip_pair_suffix("read1.1"), "read1");
    }

    #[test]
    fn test_strip_pair_suffix_dot2() {
        assert_eq!(strip_pair_suffix("read1.2"), "read1");
    }

    #[test]
    fn test_strip_pair_suffix_none() {
        assert_eq!(strip_pair_suffix("read1"), "read1");
    }

    #[test]
    fn test_extract_read_name_with_description() {
        assert_eq!(extract_read_name("SEQ_ID/1 length=100"), "SEQ_ID/1");
    }

    #[test]
    fn test_extract_read_name_no_description() {
        assert_eq!(extract_read_name("SEQ_ID/2"), "SEQ_ID/2");
    }
}
