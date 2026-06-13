// borrowing and references

pub fn borrowing_demo() {
    let x: i32 = 5; // x is the owner of the integer 5
    println!("x: {}", x);
    let y = &x; // y is a reference to the integer 5, x is still the owner of the integer 5
    println!("y: {}", y);

    let _z = &x;
    // this will not compile because z is a reference to an immutable integer,
    // and we cannot modify the value of an immutable reference.
    // z += 1;

    let mut a: i32 = 10; // a is the owner of the integer 10
    let b = &mut a; // b is a mutable reference to the integer 10
    *b += 5; // we can modify the value of a through the mutable reference b
    println!("address b points to: {:p}", b);
    println!("a: {}", a);

    immutable_borrowing_demo();
}

fn immutable_borrowing_demo() {
    let _x: i32 = 5; // x is the owner of the integer 5
    let mut _r: &i32 = &_x;
    println!("r: {}", _r);
    // *_r += 1; // this will not compile because r is a reference to an immutable integer,
    // and we cannot modify the value of an immutable reference.

    let mut _z: i32 = 10;
    let _r2: &mut i32 = &mut _z; // r2 is a reference to the integer 10
    *_r2 += 5; // we can modify the value of z through the mutable reference r2
    println!("r2: {}", _r2);

    let mut account = BankAccount {
        owner: String::from("Alice"),
        balance: 1000.0,
    };

    // immutable borrow to check balance
    account.check_balance();
    account.withdraw(200.0);
}

struct BankAccount {
    owner: String,
    balance: f64,
}

impl BankAccount {
    fn withdraw(&mut self, amount: f64) {
        if self.balance >= amount {
            self.balance -= amount;
            println!("Withdrew ${:.2}. New balance: ${:.2}", amount, self.balance);
        } else {
            println!("Insufficient funds. Current balance: ${:.2}", self.balance);
        }
    }

    fn check_balance(&self) {
        println!(
            "Account owned by {}:Current balance: ${:.2}",
            self.owner, self.balance
        );
    }
}
