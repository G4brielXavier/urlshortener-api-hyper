use ring::rand::{SecureRandom, SystemRandom};

pub fn gen_url_code() -> String {
    let sys_random = SystemRandom::new();
    let mut bytes = [0u8; 4];

    sys_random.fill(&mut bytes).expect("Error to generate random numbers.");

    let number = u32::from_ne_bytes(bytes);
    let code = number % 1000000;

    format!("{:06}", code)
}