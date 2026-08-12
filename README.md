# luhn-check

Validate or generate Luhn check digits from the terminal. Spaces and hyphens
are ignored, so grouped card numbers work as typed.

cargo run --quiet -- 7992739871 --check

`--check` is the default mode; `--generate` appends the missing digit.

| Exit | Meaning |
| ---- | ------- |
| 0 | number passes the checksum |
| 1 | number fails the checksum |
| 2 | unreadable input or bad usage |

cargo test
