pub fn adder(a: u32, b: u32) -> u32 {
    let mut data: u32 = 0;
    let mut carry = 0;
    for i in 0..32 {
        carry = ((a >> i) | 1) ^ ((b >> i) | 1);
        data |= 
    }
    data
}
