// Version sorting (Style Guide), as in rustfmt's style edition 2027; 2024 compares plain strings
mod u64_based;
mod u128_based;
mod v1_9;
mod v1_10;
mod v1_12;

// rustfmt moves a module with `macro_use` in a `cfg_attr`
mod c;
#[cfg_attr(feature = "macros", macro_use)]
mod b;
mod a;

// The comment ending the line of the last module moves with it; rustfmt leaves it on the last line
mod d; /* trailing
          block */
mod e;

// rustfmt sorts only outside of functions
fn f() {
    mod a;
    mod b;
}
