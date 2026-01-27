fn main() {
    let mut memory = [0u8; 128];

    memory[0] = 0; // Program counter

    // program instructions
    memory[1] = 10; memory[2] = 11; memory[3] = 12;

    memory[10] = 0b11111010; // 250
    memory[11] = 0b00000011; // 3
    memory[12] = 0; // Result will be stored here

    for _step in 0..2 {
        let pc = memory[0] as usize;

        let a = memory[pc + 1] as usize;
        let b = memory[pc + 2] as usize;
        let c = memory[pc + 3] as usize;

        memory[c] = !(memory[a] & memory[b]); // NAND operation

        memory[0] += 3; // Increment program counter
    }

    println!("Result: {:08b}", memory[12]);
}
