use std::cmp::PartialOrd;

fn largest<T: PartialOrd>(number_list: &[T]) -> &T {
    let mut largest_number = &number_list[0];
    for i in number_list {
        if i > largest_number {
            largest_number = i;
        }
    }
    largest_number
}

fn main() {
    println!("Hello, world!");
    let number_list = vec![20, 12, 32, 56];
    println!("The largest_number is {}", largest(&number_list));
    let char_list = vec!['a', 'b', 'b', 'c'];
    println!("The largest_char is {}", largest(&char_list));
}

// struct Point<X1, Y1> {
//     x: X1,
//     y: Y1,
// }
//
// impl<X1, Y1> Point<X1, Y1> {
//     fn mixup<X2, Y2>(self, other: Point<X2, Y2>) -> Point<X1, Y2> {
//         Point {
//             x: self.x,
//             y: other.y,
//         }
//     }
// }
//
// fn main() {
//     let p1 = Point {x:5, y:10.4};
//     let p2 = Point {x:"Hello", y:'c'};
//     let p3 = p1.mixup(p2);
//
//     println!("p3.x = {}, p3.y = {}", p3.x, p3.y);
//     // println!("p1.x = {}, p1.y = {}", p1.x, p1.y);
// }
