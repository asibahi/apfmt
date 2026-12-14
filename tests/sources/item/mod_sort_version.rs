// Version sorting (Style Guide), as in rustfmt's style edition 2027; 2024 compares plain strings
mod v1_12;
mod v1_9;
mod v1_10;
mod u128_based;
mod u64_based;

// rustfmt moves a module with `macro_use` in a `cfg_attr`
mod c;
#[cfg_attr(feature = "macros", macro_use)]
mod b;
mod a;

// The comment ending the line of the last module moves with it; rustfmt leaves it on the last line
mod e;
mod d; /* trailing
          block */

// rustfmt sorts only outside of functions
fn f() {
    mod b;
    mod a;
}
