==Alph kernel==

rustc version: rustc 1.102.0-nightly (0d885462f 2026-12-07)
ld/binutils version: GNU ld (GNU Binutils) 2.45.50.20250921

Typically I build it as follows:

```sh
cargo build $(./a x86_64 -v)
```

Requires an installation of `x86_64-elf-ld` to exist in path. This can be built
from source.
