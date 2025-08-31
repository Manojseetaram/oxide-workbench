use std::{collections::HashMap, fs};

pub fn file_string()-> String{
 fs::read_to_string("input.txt").expect("Anable to read filter")
 
}

pub fn file_operation(){
   let content = file_string();//own the string
   let mut freq : HashMap<&str, usize> = HashMap::new();
   //read the file 
   for i in content.split_whitespace(){
    //count the string word
    *freq.entry(i).or_insert(0) += 1;
   }
//print the file and
   for (i , count) in &freq{
    println!("{} {}" , i , count);
   }
   //NOW I SAVE THE INPUT.TXT STRING IN ANOTHER FILE 
   let mut output = String::new();
   for (i , count) in &freq{
    output.push_str(&format!("{} {} \n" , i , count));
   }
   fs::write("word_ferq.txt", output).expect("Unbale to red the string");
}

pub fn analyzer_operation(){

 file_operation();
}