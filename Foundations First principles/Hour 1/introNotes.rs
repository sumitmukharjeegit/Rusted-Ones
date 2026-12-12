// Rust is a compiled programming language.
// Also, it doesn't have garbage collection, so it is very fast and memory-efficient, as it resolves memory management at compile time.
// main.rs -> rustc (parsing and type checking) -> code generation and linking through the LLVM backend -> native executable machine instructions and required libraries -> operating system and CPU program execution

// rustc is a rust compiler
// cargo is a rust package manager and build system
// rustup is a rust toolchain manager
// when you create a new project you do it via cargo project name 
//  it creates a new directory with the project name and creates a Cargo.toml file and a src directory with a main.rs file in it
// toml is project manifest, it contains package information, rust edition and dependiencies and build configuration
