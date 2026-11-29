# Russel goes by Rusty

Highly experimental Rust project to prevent cognitive surrender.

## Compile and run

Very Windows style...

```
cargo build
./target/debug/russel.exe [name]
```

# Tests and Coverage

Mark your tests with `#[cfg(test)]` macro to exclude them from production build

Run tests.

```
cargo test
```

With coverage
```
cargo llvm-cov
cargo llvm-cov --html
```

## Errors

Explain compilation errors

```
cargo --explain <error code>
```

```
cargo --explain E0382
rustc --explain E0382
```