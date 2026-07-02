# luhn-check

Validate or generate Luhn check digits from the terminal. Spaces and hyphens
are ignored, so grouped card numbers work as typed.

cargo run --quiet -- 7992739871 --check

`--check` is the default mode; `--generate` appends the missing digit.
Exit codes are 0 for a valid number, 1 for an invalid one and 2 for bad input.

cargo test
