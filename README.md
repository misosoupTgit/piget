# piget

A fast and efficient multi-precision Pi calculation library and CLI tool using Chudnovsky's algorithm and binary splitting.

## Library Usage

### Adding Dependency

Add the following to your `Cargo.toml`:

```toml
[dependencies]
piget = "0.1.0"
```

### Example

```rust
use piget::get_pi;

fn main() {
    // Calculate Pi to 100 decimal places as a String
    let pi_100 = get_pi!(100);
    println!("{}", pi_100);

    // Calculate Pi to the default 2 decimal places ("3.14")
    // Note: Requesting 2 decimal places will trigger a compile-time deprecation warning.
    // (This encourages hardcoding constant values like "3.14" directly in your code for performance.)
    let pi_default = get_pi!();
    println!("{}", pi_default);
}
```

## CLI Usage

Run the program with the number of decimal places you want to retrieve. The output will be written to standard output (stdout).

```bash
# Calculate 10 decimal places and print to stdout
$ cargo run --release -- 10
3.1415926535

# Default to 2 decimal places if the argument is omitted
$ cargo run --release
3.14

# Redirect the output to a file
$ cargo run --release -- 1000000 > pi_1m.txt
```

## License

MIT License
