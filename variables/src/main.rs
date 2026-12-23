fn main() {
    let x = 5;

    let x = x + 1;

    {
        let x = x * 5;

        println!("Value of x in inner scopre is: {x}");
    }

    println!("Value of x is: {x}");
}
