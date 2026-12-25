# derisk-nearest

Turns one kind of number into the nearest value of another, for derisk's crates.

`clippy::pedantic` denies `as` where it can cut, round or wrap a number. Use
`From` where every value fits and `try_from` where a value should fit. Use
`Nearest` for the rest: a fraction is cut off, a number out of range becomes the
end of the range, and NaN becomes 0.

```rust
use derisk_nearest::Nearest;

let pixels: i32 = 41.7_f32.round().nearest();
assert_eq!(pixels, 42);
```
