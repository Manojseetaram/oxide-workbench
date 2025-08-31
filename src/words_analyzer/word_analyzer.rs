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

// 2. Line and lenght count how many chars are there also including space
pub fn count_lines<'a>(s : &'a String)-> HashMap<&'a str , usize>{
    let mut line_map: HashMap<&'a str,usize> = HashMap::new();
    
    for i in s.lines(){
      line_map.insert(i, i.len());
    }
    line_map

    
}
pub fn lenth_word(){
    let content = file_string();
    let fqrt = count_lines(&content);
    println!("{:?}", fqrt);
    let mut output = String::new();
    for (i , count) in &fqrt{
        output.push_str(&format!("{} , {}" , i , count));
    }
    fs::write("count.txt", output).expect("Unbale to word count")
}
//3.
pub fn most_frequent_word<'a> (s : &'a [&'a str])-> Option<&'a str>{
    let mut freq:HashMap<&'a str , usize> = HashMap::new();
    for word in s {
        *freq.entry(word).or_insert(0) += 1;
    }
    let mut max_word: Option<&str> = None;
    let mut max_count = 0;
    for (word , count) in &freq{
       if *count > max_count {
       max_count = *count;
      max_word = Some(*word); // store the reference
}
    }
     max_word



}
pub fn repeated_word(){
   let contents = file_string();
   let word: Vec<&str> = contents.split_whitespace().collect();
   let fqrt = most_frequent_word(&word);
   println!("{:?}", fqrt);

   let mut  output = String::new();
   if let Some(word) = fqrt{
   output.push_str(word);
   }
   fs::write("repeted_word.txt", output).expect("Unbale the repeted word count")
}
pub fn analyzer_operation(){
 repeated_word();
 file_operation();
 lenth_word();
 
}
