fn adder(a: u32, b: u32) -> u32 {
    let generate: u32 = a & b;
    let propogate: u32 = a ^ b;
    let mut carry: u32 = generate;
    carry |= propogate & (carry << 1);
    carry |= propogate & (carry << 2);
    carry |= propogate & (carry << 4);
    carry |= propogate & (carry << 8);
    carry |= propogate & (carry << 16);
    propogate ^ (carry << 1)
}

fn main() {
    let a = adder(711, 14);
    println!("{}", a);
}
