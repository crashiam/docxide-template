# docxte - a minimal .docx templates for Rust.

`docxte` is a Rust crate for working with `.docx` templates.

## Usage

Add this to Cargo.toml
```bash
[dependencies]
docxte = { git = "https://github.com/crashiam/docxte.git", branch = "main" }
```

Using `{{ var_name }}` for placeholder.

```rust
use docxte::{Context, Pair};
use std::path::Path;

fn main() {
    let pairs = vec![
        Pair::new("{{ first_name }}", "Maria"),
        Pair::new("{{ product_name }}", "lovely"),
    ];

    let template = "examples/basic/templates/hello-world.docx";
    let filename = Path::new("output/").join("hello-maria.docx");

    let mut context = Context::new(template).unwrap();
    context.render(&pairs).unwrap();
    context.save(&filename).unwrap();
}
```

## Project 

`docxte` started as a fork of the awesome [docxide-template](https://github.com/sverrejb/docxide-template), a Type safe MS Word templates for rust. 
I personally don't really need the codegen and type-safe derive API for this (they are awesome tbh). 
So, I decided to make it minimal by removing the derive API, also keep `zip` as the only dependency with no default feature. 
It then differs a lot with the original `docxide-template`, so it would be better to give it a new name.
And here is `docxte` a `docx` template. It's small and does it's job.

Anyway, I treat `docxte` as a fun project to explore and learn Rust.

## License

MIT
