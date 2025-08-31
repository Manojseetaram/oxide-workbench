use std::{collections::HashMap, fs};

pub fn read_the_file()-> String{
    fs::read_to_string("input.txt").expect("unbale the text")
}
pub fn count_chars(){
    let contents = read_the_file();
    let mut fqrt : HashMap<char, usize> = HashMap::new();
    for i in contents.chars(){
         
        *fqrt.entry(i).or_insert(0) += 1;
       
    }
    for (i , count ) in &fqrt{
        println!("{} {}" , i , count)
    }

    let mut output = String::new();

    for (i , count) in  &fqrt {
   output.push_str(&format!("{} {} \n " , i , count));
    }

   fs::write("chars.txt", output).expect("Unbale to the read the chars")

}
pub fn char_analyzer(){
    count_chars();
}