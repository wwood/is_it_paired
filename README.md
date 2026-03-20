# is_it_paired

Quickly check whether a FASTA/FASTQ file contains interleaved paired reads.

Reads are considered paired when consecutive pairs share the same name after stripping trailing `/1`, `/2`, `.1`, or `.2` suffixes.

## Install

```
cargo install --path .
```

## Usage

```
is_it_paired <INPUT> [-n <NUM_READS>] [-c]
```

- `INPUT` — FASTA/FASTQ file (gzip/bzip2/xz/zstd supported via needletail), or `-` for stdin
- `-n, --num-reads` — number of reads to check (default: all)
- `-c, --count` — output paired/unpaired counts as JSON instead of a simple verdict

## Examples

```sh
# Simple check
is_it_paired reads.fastq.gz
# paired

# Check only the first 100 reads
is_it_paired reads.fq -n 100
# unpaired

# JSON counts
is_it_paired reads.fastq --count
# {"paired":1000,"unpaired":0}

# Read from stdin
cat reads.fq | is_it_paired - -c
# {"paired":500,"unpaired":2}
```
