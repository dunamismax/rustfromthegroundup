use std::mem::size_of;

#[repr(C)]
struct A {
    _x: u8,
    _y: u64,
    _z: u8,
}

#[repr(C)]
struct B {
    _y: u64,
    _x: u8,
    _z: u8,
}

fn main() {
    println!("a = {}, b = {}", size_of::<A>(), size_of::<B>());
}
