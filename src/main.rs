#[derive(Debug)]
struct Rectangle {
    width : u32,
    height : u32,
}

impl Rectangle { // what does the impl means the impl is the implmentation on the Rectangle
    fn area(&self)-> u32{ // the &self means we are giving the imutable reference of the react_1 so the self can access the width and height 
        self.width * self.height
    }

    fn width (&self)-> bool{ // see we are naming the width function same as a width field when we call this in the main then we are telling the width() rust compiler analyze this as a method and when we call width the rust compiler analyze it as a field
        self.width > 0 
    }

    // we will make another method to check that if one rectangle holds the other rectangle or not if it holds we return true and if it not we return false

    fn can_hold(&self , rect : &Rectangle) -> bool{
        self.width >= rect.width && self.height >= rect.height // here we are checking the self.width which points to the instance which we called and rect.width which will be the passed parameter and the type is of Rectangle
    }
}

struct  Marks {
    go : u32,
    rust : u32,
    ts : u32,
}
impl Marks {
    fn passed (&self , other_student_marks : &Marks )-> bool{
        let self_marks = self.go + self.rust + self.ts;
        let other_stud = other_student_marks.go + other_student_marks.rust + other_student_marks.ts;
        self_marks > other_stud
    }
}
#[derive(Debug)]
struct  Books {
    title : String,
    pages : u32,
}

impl Books {
    fn new (title : &str , pages : u32) -> Self{ // here we are returining the self which means we are returining the book instance it self
        Self { 
            title : String::from(title),
            pages
         }
    }

    fn short_story(title : &str)-> Self{ // see here also we are returing the self instance which is bookd
        Self {
            title : String::from(title),
            pages : 440
         }
    }

    fn describe (&self) {
        println!("the book is :{} and has a pages of : {}" , self.title , self.pages);
    }
}


// impl means we are implementing the method in the Reactangle 
// when we call the self then that self points to the react_1 
// make sure that here we are passing the &reference not the ownership if we pass the ownership then the react_1.width and height are not used 

//&self -> react_1 {} 
fn main() {
    println!("Hello, world!");
    let react_1: Rectangle = Rectangle{ // see when we make the instance of the rectangle react_1.width and react_1.height and react_1.area() can be accessed so when we give the &self access then the self access the these width and height 
        width : 10,
        height : 20
    }; 

    let area_res: u32 = react_1.area();
    println!("area is : {}" , area_res);

    // another variable 
    let react_2: Rectangle = Rectangle{
        width : 15,
        height : 30
    };
    let area_res_2: u32 = react_2.area(); // whenever we are calling this function the react_2.area() this goes to the area function and the &self points to the react_2 {} object make sure that we are accessing the react_2.width and react_2.height so we are sharing the immutable references 
    println!("area 2 is :{}" , area_res_2);

    // we can pass the other parameters in the methods and annotate the data types for it 
    // instead of taking the parameter rect : &Rectangle we use the &self see here we are using the &Rectangle right becoz it is very very important that we give borrow not the ownership and this will be applicable for &self also so that it takes the reference borrowing not the ownership

    let react_3 = Rectangle{
        width : 50 ,
        height : 60,
    };

    println!("answer is :{}" , react_2.width()); // rust analyze this as a method
    let ans: bool = react_2.can_hold(&react_3); // see here the react_2 which will be &self and we are accessing the &self's width and height and that we are comparing to the react_3's width and heigth 
    println!("ans for can_hold function : {}" , ans);

    let vinod = Marks{
        go : 88,
        rust : 97,
        ts : 95,
    };

    let topper: Marks = Marks{
        go : 50,
        rust : 59,
        ts : 66
    };

    let marks_ans: bool = vinod.passed(&topper); // here we are passing the reference means it wont take the ownerships
    println!("vinod is passed or ? : {}" , marks_ans);

    // we will discuss about the associated functions
    // what are the associated functions all the functions defined within an impl block are called associated functions 
    // we can define the associated functions that don't have the &self as a first parameter and hence they don't called as a methods becoz they don't have the instances 

    // we have seen some methods on the String::from("hello") string right 

    let mut s1 = String::from("piyush garg");
    s1.push_str("vinod"); 

    // pub fn push_str(&mut self, string: &str) {
    //     self.vec.extend_from_slice(string.as_bytes())
    // } see this is the function push_str which is written by the rust here the push_str takes the &self as a first parameter and then it performs some actions and takes the string : &str as a second parameter and appends the string 

    // okay we will discuss about the associated functions 
    // the associated functions don't take the &self or &mut self as a first parameters

    // to understand the associated functions we will take the one of the best examples 
    let b1 = Books::new("Rust is a memory safe lang", 500); // using this we have created a new book instance
    let b2 = Books::short_story("A low level programing lang "); // here also same these are called associative functions
    
    b1.describe();
    b2.describe();
    println!("b1 {:#?} and b2 {:#?}" , b1, b2);

}

// and make sure that the rust follows the self variable as a first paramter only and the reference is shared not the mutable reference if try to use the self as second parameter rust will throw the error unexpected `self` parameter in function must be the first parameter of an associated function

// what is the methods when we declare the function inside using the impl structs that are called methods
// today we will discuss about the metod syntax and what is self and how we can declare the methods in the structs
// why we require the method syntax why it is usefully and how it is usefully first in terms of readability and when we declare the methods in the structs then it will be more in terms of context 
//methods are similar to functions , we declare the with fn keyword and takes the parameter and returns the value , unlike functions methods are defined within the context of the structs  
// self what is the self in the rust it is similar to the this keyword in the js or ts why we need the self &self and &mut self see the self points to the instances of the variable or values &self means we are sharing the references and &mut self means were giving the mutable references that's it 
// impl what is the impl the impl stands for the implementation on the Rectangle struct 

// associated functions 