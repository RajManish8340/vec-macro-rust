macro_rules! veca {
    ($($element:expr), *) => {{
        const C: usize = $crate::count![@COUNT ; $($element), *];

        let mut vs = Vec::with_capacity(C) ;
        $(vs.push($element);)*
        vs
    }};

    ($($element:expr,) *) => {{
        $crate::avec![$($element), *]
    }};

    ($element:expr; $count:expr) => {{
        let mut vs = Vec::new();
        vs.resize($count , $element);
        vs
    }}
}
#[macro_export]
macro_rules! count {
    (@COUNT ; $($element:expr),*) => {
        <[()]>::len(&[$($crate::count![@SUBST; $element]), *])
    };
    (@SUBST; $_element:expr) => {()}
}

#[test]
fn empty() {
    let x: Vec<u32> = veca![];
    assert!(x.is_empty())
}

#[test]
fn single() {
    let x: Vec<u32> = veca![69];
    assert!(!x.is_empty());
    assert_eq!(x[0], 69);
    assert_eq!(x.len(), 1);
}

#[test]
fn double() {
    let x: Vec<u32> = veca![69, 96];
    assert_eq!(x.len(), 2);
    assert_eq!(x[0], 69);
    assert_eq!(x[1], 96);
}

#[test]
fn clone_2() {
    let x: Vec<u32> = veca![69 ; 2];
    assert_eq!(x.len(), 2);
    assert_eq!(x[0], 69);
    assert_eq!(x[1], 69);
}

#[test]
fn clone_2_but_different() {
    let mut y = Some(69);
    let x = veca!(y.take().unwrap() ;2);
    assert_eq!(x.len(), 2);
    assert_eq!(x[0], 69);
    assert_eq!(x[1], 69);
}
