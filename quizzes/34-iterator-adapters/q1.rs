fn main() {
    let nums = [1, 2, 3];
    let mut calls = 0;
    {
        let _iter = nums.iter().map(|&x| {
            calls += 1;
            x * 2
        });
    }
    println!("calls = {calls}");
}
