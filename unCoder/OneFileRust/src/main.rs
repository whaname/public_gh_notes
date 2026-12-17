mod struct_utils;

fn main() {
/* struct Lesson
    let rect = struct_utils::Rectangle{
        top_left: struct_utils::Point{x: 3f32, y: 3f32},
        bottom_right: struct_utils::Point{x: 4f32, y: 2f32}
    };
    println!("The rectangle is {:?}, the area of rectangle is {}", &rect, struct_utils::rect_area(&rect));
*/
let sqr_point = struct_utils::Point{x: 3f32, y: 3f32};
let height = 3f32;
let sqr = struct_utils::squarilize(sqr_point, height);
println!("The square: {:?}, square area: {:?}.", sqr, struct_utils::rect_area(&sqr));
}
 