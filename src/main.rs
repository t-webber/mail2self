use core::error::Error;
use core::time::Duration;
use std::io::{Write, stdout};
use std::thread::sleep;
use std::time::{SystemTime, UNIX_EPOCH};

use lettre::transport::smtp::extension::ClientId;
use lettre::{Message, SmtpTransport, Transport};

fn input(message: &str) -> Result<String, Box<dyn Error>> {
    print!("{message} ");
    stdout().flush()?;
    Ok(std::io::stdin().lines().next().unwrap()?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let mid = format!("<jaimerust{}@rust.rs>", now);

    let from = input("From:")?;
    let to = input("To:")?;

    let email = Message::builder()
        .from(from.parse()?)
        .to(to.parse()?)
        .message_id(Some(mid))
        .date_now()
        .body(String::from("test"))?;

    let cid = ClientId::Domain(from.split('@').nth(1).unwrap().into());

    let mailer = SmtpTransport::builder_dangerous(input("Mx:")?)
        .hello_name(cid)
        .build();

    println!(
        "Sending email:\n{}",
        String::from_utf8_lossy(&email.formatted())
    );

    let mut attempts = 0;
    while attempts < 5 {
        match mailer.send(&email) {
            Ok(_) => {
                println!("Sent!");
                break;
            }
            Err(e) if e.is_transient() && format!("{e:?}").contains("Greylisted") => {
                println!(
                    "Greylisted, the server should authorise this email shortly, will try again in 5 minutes..."
                );
                sleep(Duration::from_secs(500));
                attempts += 1;
            }
            Err(e) => {
                println!("Permanent failure: {:?}", e);
                break;
            }
        };
    }

    Ok(())
}
