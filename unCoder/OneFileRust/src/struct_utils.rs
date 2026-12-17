#! [allow(dead_code)]

# [derive(Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32
}

# [derive(Debug)]
pub struct Rectangle {
    pub top_left: Point,
    pub bottom_right: Point
}

pub fn rect_area(
    Rectangle {
        top_left: Point {x: x1, y: y1},
        bottom_right: Point {x: x2, y: y2}
    }: &Rectangle
) ->f32 {
    (x2-x1)*(y1-y2)
}

pub fn squarilize(Point {x: x, y: y}: Point, h: f32 ) -> Rectangle {
    Rectangle {
        top_left: Point {x: x, y: y},
        bottom_right: Point {x: x+h, y: y-h}
    }
}

