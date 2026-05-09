use core::error::Error;
use std::io::{Write, stdout};
use std::time::{SystemTime, UNIX_EPOCH};

use lettre::{Message, SmtpTransport, Transport};

fn input(message: &str) -> Result<String, Box<dyn Error>> {
    print!("{message} ");
    stdout().flush()?;
    Ok(std::io::stdin().lines().next().unwrap()?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let mid = format!("<jaimerust{}@rust.rs>", now);

    let from = input("From (any email): ")?;
    let to = input("To (email from a Google workspace)")?;
    let confirm =
        input(&format!("This will send an email to {to}, send? [y/N]"))?.to_ascii_lowercase();
    if confirm != "y" && confirm != "yes" {
        Err("Cancelled")?
    }

    let email = Message::builder()
        .from(from.parse()?)
        .to(to.parse()?)
        .message_id(Some(mid))
        .date_now()
        .body(String::from("test"))?;

    let mailer = SmtpTransport::builder_dangerous("aspmx.l.google.com").build();

    mailer.send(&email)?;

    println!("Sent!");
    Ok(())
}
