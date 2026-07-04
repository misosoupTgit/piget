use std::env;
use std::time::Instant;

fn main() {
    let args: Vec<String> = env::args().collect();
    
        let pi_str = if args.len() < 2 {
        eprintln!("Calculating pi to 2 digits...");
        let start_time = Instant::now();
        let val = piget::get_pi!(); // Compile-time warning triggered here
        eprintln!("Total calculation time: {:.2?}", start_time.elapsed());
        val
    } else {
        let digits: usize = args[1].parse().expect("Please provide a valid number of digits");
        eprintln!("Calculating pi to {} digits...", digits);
        let start_time = Instant::now();
        let val = piget::get_pi!(digits);
        eprintln!("Total calculation time: {:.2?}", start_time.elapsed());
        val
    };
    
    println!("{}", pi_str);
}
