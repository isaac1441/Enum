
enum Fruit {
    Apple(String),
    Banana(String),
    Tomato(String),
}

struct Inventory {
    fruit: Vec<Fruit>,
}

impl Inventory {
    fn available_fruits(&self) {
        for x in &self.fruit{
            match x {
                Fruit::Apple(_) => println!("Apple available"),
                Fruit::Banana(_) => println!("Banana available"),
                Fruit::Tomato(_) => println!("Tomato available"),
            }
        }
    }

    fn tell_me_joke(fruit: &Fruit) {
        match fruit{
            Fruit::Apple(joke) => println!("Apple joke: {}", joke),
            Fruit::Banana(joke) => println!("Banana joke: {}", joke),
            Fruit::Tomato(joke) => println!("Tomato joke: {}", joke),
        }
    }
}

fn main(){
    let a = "Apples are a really popular fruit, and at its core, it might be one of the best fruits to make some jokes about.".to_string();
    let b = "Prepare to peel my wrath!!".to_string();
    let t = "What did the tomato say to the other tomato during a race? Ketchup.
".to_string();
    let fruits = vec![Fruit::Banana(b),Fruit::Apple(a),Fruit::Tomato(t)];
    let grocery_store = Inventory {
        fruit:fruits,
    };
   grocery_store.available_fruits();

   for fruit in &grocery_store.fruit{
    Inventory::tell_me_joke(fruit);
   }
}
