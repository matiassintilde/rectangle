#[derive(Clone)] // This is needed to add the clone method to Point
struct Point {
    x:f32,
    y:f32,
}

#[derive(Clone)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

fn rect_area(rect:&Rectangle)->f32{
    let height = get_height(&rect);
    let width = get_width(&rect);
    return height * width;
}

fn get_width(rect:&Rectangle)->f32{
    let width = rect.bottom_right.x - rect.top_left.x;
    return width
}

fn get_height(rect:&Rectangle)->f32{
    let height = rect.top_left.y - rect.bottom_right.y;
    return height
}

fn main() {
    println!("This is a simple example of using sturcts in Rust.");
    println!("Creating new Rectangle");
    let rect_1 = Rectangle{
        top_left: Point{x:0.,y:5.},
        bottom_right: Point{x:5.,y:0.}
    };
    println!("The rectangle starts at x: {}  y:{}",rect_1.top_left.x , rect_1.top_left.y);
    println!("The rectangle ends at at x: {}  y:{}",rect_1.bottom_right.x , rect_1.bottom_right.y);

    //let width = rect_1.bottom_right.x - rect_1.top_left.x;
    let width = get_width(&rect_1);
    println!("rectangle's width is {}",width);
    
    // let height = rect_1.top_left.y - rect_1.bottom_right.y;
    let height = get_height(&rect_1);
    println!("rectangle's height is {}", height);

    let area= rect_area(&rect_1);
    println!("Rectangle area is {}", area);
}
