// `mod name;` declarations on consecutive lines are sorted with their comments and attributes
mod parser; // trailing
pub mod lexer;
/// Doc comment
#[cfg(feature = "ast")]
pub(crate) mod ast;
mod r#type;
#[cfg(windows)]
mod sys;
#[cfg(unix)]
mod sys;

// A blank line, a comment line and another item start a new group
mod z;
// own line
mod y;
mod x {}
mod w;
mod v;

// `#[macro_use]` and skipped modules stay, and others do not move across them
mod d;
mod c;
#[macro_use]
mod macros;
mod b;
mod a;
#[rustfmt::skip]
mod   s;
mod r;

mod u; mod t;

mod inner {
    mod b;
    /** Block
     *    comment */
    mod a;
    use d;
    use c;
}

// Not sorted in function bodies
fn f() {
    mod b;
    mod a;
}
