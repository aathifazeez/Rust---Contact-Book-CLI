use clap::{Parser, Subcommand};
use comfy_table::{presets::UTF8_FULL, Table};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

const CONTACTS_FILE: &str = "contacts.json";

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Contact {
    id: u32,
    name: String,
    phone: String,
    email: Option<String>,
}

#[derive(Parser, Debug)]
#[command(name = "rcontact", version, about = "Contact Book CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Add {
        #[arg(long)]
        name: String,

        #[arg(long)]
        phone: String,

        #[arg(long)]
        email: Option<String>,
    },

    List,

    Search {
        #[arg(long)]
        name: String,
    },

    Delete {
        #[arg(long)]
        id: u32,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { name, phone, email } => {
            let mut contacts = load_contacts();
            let next_id = contacts.iter().map(|c| c.id).max().unwrap_or(0) + 1;

            let contact = Contact {
                id: next_id,
                name,
                phone,
                email,
            };
            contacts.push(contact);
            if let Err(e) = save_contacts(&contacts) {
                eprintln!("Failed to save contacts: {e}");
                std::process::exit(1);
            }
            println!("Contact added with ID {}", next_id);
        }

        Commands::List => {
            let contacts = load_contacts();
            if contacts.is_empty() {
                println!("No contacts found.");
            } else {
                print_table(&contacts);
            }
        }

        Commands::Search { name } => {
            let contacts = load_contacts();
            let needle = name.to_lowercase();

            let matches: Vec<Contact> = contacts
                .into_iter() // here it will give ownership of each contact item 
                .filter(|c| c.name.to_lowercase().contains(&needle)) // &needle - we use for the partial match
                .collect();

            if matches.is_empty() {
                println!("No matching contacts found.");
            } else {
                print_table(&matches);
            }
        }

        Commands::Delete { id } => {
            let mut contacts = load_contacts();
            let original_len = contacts.len();

            contacts.retain(|c| c.id != id);

            if contacts.len() == original_len {
                println!("No contact found with ID {id}. (Nothing deleted)");
                return;
            }

            if let Err(e) = save_contacts(&contacts) {
                eprintln!("Failed to save contacts: {e}");
                std::process::exit(1);
            }
            println!("Deleted contact with ID {id}");
        }
    }
}

fn load_contacts() -> Vec<Contact> {
    if !Path::new(CONTACTS_FILE).exists() {
        return vec![];
    }

    //here i used simple error handlin
    let data = match fs::read_to_string(CONTACTS_FILE) {
        Ok(s) => s,
        Err(_) => return vec![],
    };

    serde_json::from_str(&data).unwrap_or_else(|_| vec![])
}

fn save_contacts(contacts: &Vec<Contact>) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(contacts).unwrap_or("[]".to_string()); //in here we are convert this into JSO string
    fs::write(CONTACTS_FILE, json)
}

fn print_table(contacts: &Vec<Contact>) {
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec!["ID", "Name", "Phone", "Email"]);

    for c in contacts {
        table.add_row(vec![
            c.id.to_string(),
            c.name.clone(),
            c.phone.clone(),
            c.email.clone().unwrap_or_else(|| "-".to_string()),
        ]);
    }

    println!("{table}");
}

