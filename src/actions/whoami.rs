use whoami::username;

pub fn whoami() {
    let username = username();
    println!("I am {}, a hero of filesystem", username);
}
