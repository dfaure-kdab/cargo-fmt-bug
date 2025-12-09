fn main() {
    let opt = Some(1);
    if let Some(val) = opt
        && val == 1
    {
        println!("yes");
    }
}
