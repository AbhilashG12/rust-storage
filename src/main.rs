use serde::{Deserialize,Serialize};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::ErrorKind;

const DB_PATH : &str = "store.json";

#[derive(Debug,Serialize,Deserialize,Default)]
struct Database {
    store : HashMap<String,String>,
}

impl Database {
    fn load() -> Result<Database,std::io::Error>{
        match fs::read_to_string(DB_PATH){
            Ok(content)=>{
                let db : Database = serde_json::from_str(&content)?;
                Ok(db)
            }
            Err(e) if e.kind() ==ErrorKind::NotFound =>{
                println!("No Database file found at {}  , creating a new one",DB_PATH);
                Ok(Database::default())
            }
            Err(e)=>{
                Err(e)
            }
        }
    }

    fn save(&self)->Result<(),std::io::Error>{
        let content = serde_json::to_string_pretty(self).expect("Failed to serialize database to JSON");

        fs::write(DB_PATH, content)
    }

    fn add(&mut self,key:String,value:String){
        self.store.insert(key, value);
        println!("Value added");
    }

    fn get(&self,key:&str){
        match self.store.get(key){
            Some(val)=>print!("Value is {}",val),
            None => println!("Error , key not found"),
        }
    }

    fn remove(&mut self,key:&str){
        match self.store.remove(key){
            Some(_)=>println!("Value removed {}",key),
            None => println!("Error , key not found"),
        }
    }

    fn list_all(&self){
        if self.store.is_empty(){
            println!("Database is empty");
            return;
        }

        println!("~~~--->>>All key value pairs<<<---~~~");
        for (k,v) in &self.store{
            println!("--{}:{}",k,v);
        }
        println!("-------------------------------------")
    }

}

fn main(){
    let mut db = Database::load().expect("Failed to load database");

    let args : Vec<String> = env::args().collect();

    if args.len() < 2{
        print_usage();
        return;
    }

    let command = &args[1];

    match command.as_str(){
        "add" =>{
            if args.len() !=4 {
                eprintln!("Error : Add command needs a key and a value");
                print_usage();
                return;
            }
            db.add(args[2].clone(),args[3].clone());
            db.save().expect("Error : couldnt save database");

        },

        "get" =>{
            if args.len() != 3{
                eprintln!("Error : 'get' command needs a key");
                print_usage();
                return;

            }
            db.get(&args[2]);
        },

        "remove" =>{
            if args.len() != 3{
                eprintln!("Error : 'remove' command need a key");
                print_usage();
                return;
            }
            db.remove(&args[2]);
            db.save().expect("Failed to save to database");

        },

        "list" =>{
            if args.len() != 2{
                eprintln!("Error : 'list' command takes no additional commands");
                print_usage();
                return;
            }
            db.list_all();
        },
        _ =>{
            eprintln!("Error : Unknown command '{}' ",command);
            print_usage();
        }


    }
}


fn print_usage() {
    eprintln!("\n--- Simple Key-Value Store Usage ---");
    eprintln!("  cargo run add <key> <value>   - Add a key-value pair");
    eprintln!("  cargo run get <key>           - Get the value for a key");
    eprintln!("  cargo run remove <key>        - Remove a key-value pair");
    eprintln!("  cargo run list                - List all key-value pairs");
    eprintln!("\nNote: If your key or value contains spaces, wrap it in quotes.");
    eprintln!(r#"  Example: cargo run add "my key" "this has spaces""#);
}



