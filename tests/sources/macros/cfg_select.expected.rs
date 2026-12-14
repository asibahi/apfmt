// The arms of `cfg_select!` are formatted as those of a `match`, as in rustfmt since 1.12
cfg_select! {
    windows => {
        mod a;
        pub fn f() {
            g()
        }
    }
    all(unix, not(target_os = "linux")) => {
        struct X;
    }

    // own line
    feature = "x" => {} // trailing
    any(
        target_os = "aaaaaaaaaaaaaaaaaaaaaaaaaaa",
        target_arch = "bbbbbbbbbbbbbbbbbbbbbb",
        c,
    ) => {
        struct Y;
    }
    _ => {
        compile_error!("a")
    }
}

impl A {
    cfg_select! {
        windows => {
            fn a(&self) {
                g()
            }
        }
        _ => {
            const X: u8 = 1;
        }
    }
}

fn f() {
    cfg_select! {
        windows => {
            g(1);
            h()
        }
        _ => h(),
    }
    let x = cfg_select! {
        windows => 1,
        unix => foo(2),
        true => 3,
        _ => {
            if a {
                b
            } else {
                c
            }
        }
    };
    g(cfg_select! {
        windows => "a",
        _ => "b",
    });
    std::cfg_select! {
        windows => return,
        _ => unsafe { f() },
    }
    match x {
        A => core::cfg_select! {
            windows => 1,
            _ => 2,
        },
        B => 3,
    }
    let a = cfg_select! {};
}

macro_rules! m {
    ($x:expr) => {
        cfg_select! {
            windows => $x,
            all(a, b) => {
                g($x);
                h()
            }
        }
    };
    ($($x:tt)*) => {
        cfg_select! {
            windows => {
                $($x)*
            }
        }
    };
}

// Copied: another macro, other delimiters, arms that do not parse, a comment in a predicate
fn copied() {
    a::cfg_select! { windows => { g( 1 ) } }
    cfg_select!( windows => g( 1 ), _ => 2 );
    cfg_select! { windows => { a b } _ => { g( 1 ) } }
    cfg_select! { $x => { g( 1 ) } }
    cfg_select! { all(a, /* c */ b) => { g( 1 ) } }
}
