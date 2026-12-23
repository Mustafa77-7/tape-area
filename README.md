# tape-area

Parse lengths the way people write them from a tape measure, and work out square footage.
No dependencies, no unsafe code.

```rust
use tape_area::{parse_area, parse_length};

// 12 feet 6 1/2 inches
let wall = parse_length("12' 6 1/2\"")?;
assert_eq!(wall.inches(), 150.5);

let room = parse_area("14' 6\" x 11' 3\"")?;
assert_eq!(room.square_feet(), 163.125);
# Ok::<(), tape_area::ParseError>(())
```

## The mistake this prevents

`12' 6"` is 12.5 feet, not 12.6. Typing 12.6 into a calculator is a common slip, and it is easy to miss
because the answer looks reasonable. This crate reads feet and inches as separate units.

## What it reads

| Input | Meaning |
|---|---|
| `12' 6"`, `12'-6"`, `12 ft 6 in`, `12ft6in` | 12 feet 6 inches |
| `12' 6` | 12 feet 6 inches (a bare number after feet is inches) |
| `6 1/2 in`, `6-1/2"`, `6½"` | 6.5 inches |
| `12` | 12 feet |
| `3.5 m`, `350 cm`, `3500 mm`, `2 yd` | metric and yards |

An area is two lengths joined by `x`, `×`, `*` or `by`. If only one side has a unit, the other side
borrows it, so `4 x 5 m` is 4 metres by 5 metres. Commas are rejected, because `1,200` and `1,5` mean
different things in different countries.

Conversions use the international foot, exactly 0.3048 m.

## Command line

```text
cargo install tape-area
tape-area "14' 6\" x 11' 3\"" "8' 9\" x 6' 4\""
```

Each argument is one rectangle. An L-shaped room is two rectangles, and the total is printed last.

I also built [CalculatesSqft](https://calculatessqft.com/), a web calculator for the same job.

## License

MIT
