macro_rules! my_vec {
    ( $( $item:expr ),+ $(,)? ) => {{
        let mut v = Vec::new();
        $( v.push($item); )+
        v
    }};
}

fn main() {
    let v = my_vec![10, 20, 30,];
    println!("vec = {v:?}");
}
