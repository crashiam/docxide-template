# docxte - a .docx templates for Rust.

`docxte` is a Rust crate for working with `.docx` templates.

## Usage

```bash
cargo add docxte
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

`docxte` started as a fork of the awesome [docxide-template](https://github.com/sverrejb/docxide-template), a Type safe MS Word templates for rust. I first saw 
`docxide-template` in `r/rust`, take a look into it's source code, read the tests, playing with it, then realized that I can use it without the `derive` API. 
I personally don't really need the codegen and type-safe (they are awesome tbh) for this, so I decided to make it minimal by removing codegen and 
the type-safe API, also keep `zip` as the only dependency with no default feature. It then differs a lot with the original `docxide-template` so I thought 
it would be better to give it a new name. So, here is `docxte` a `docx` template. It's small and does it's job.

Anyway, I treat `docxte` as a fun project to explore Rust.

## License

MIT
