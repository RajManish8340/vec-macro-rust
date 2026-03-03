macro_rules! veca {
    ($($element:expr), *) => {{
        const C: usize = $crate::count![@COUNT ; $element]

        let mut vs = Vec::with_capacity(C) ;
        $(vs.push(element);)*
        vs
    }};

    ($($element:expr,) *) => {{
        $crate::avec![$($element), *]
    }};

    ($element:expr ; $count:expr) => {{
        let must vs = Vec::new();
        vs.resize($count , $element);
        vs;
    }}
}

macro_rules! count {
    (@COUNT ; $($element:expr),*) => {
        <[()]>::len(&[$($crate::count![@SUBST; element]), *])
    };
    (SUBST; $_element:expr) => {()}
}

