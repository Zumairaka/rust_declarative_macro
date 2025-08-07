// declarative macros for expression
macro_rules! expression {
    ($args: expr) => {
        $args
    };
}

// create a vector using a vector
macro_rules! vector {
    ($($x: expr), *) => {{
        let mut new_array = Vec::new();
        $(
            new_array.push($x);
        )*
        new_array
    }};
}

fn main() {
    let ans = expression!(2 * 3 + 10);
    println!("ans {}", ans);

    let vector_new = vector!(1, 2, 3, 4);
    println!("{}", vector_new[2]);
}
