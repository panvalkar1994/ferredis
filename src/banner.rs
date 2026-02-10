const BANNER: &str = r#"
    ___                     _ _     
   / __\__ _ __ _ __ ___  __| (_)___ 
  / _\/ _ \ '__| '__/ _ \/ _` | / __|
 / / |  __/ |  | | |  __/ (_| | \__ \
 \/   \___|_|  |_|  \___|\__,_|_|___/
                                     
      🦀 Redis, but in Rust 🦀
"#;

pub fn print_banner(address: &str, port: u16, version: &str) {
    println!("{}", BANNER);
    println!("  Version:  {}", version);
    println!("  Server:   {}:{}", address, port);
    println!();
}
