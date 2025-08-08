fn main() {

    let days_of_christmas = [
        "first", "second", "third", 
        "fourth", "fifth", "sixth", 
        "seventh", "eighth", "ninth", 
        "tenth", "eleventh", "twelfth"];


    let gifts_of_each_day = [
        "A partridge in a pear tree", 
        "Two turtle doves", "Three French hens", "Four calling birds", 
        "Five golden rings", "Six geese a-laying", "Seven swans a-swimming", 
        "Eight maids a-milking", "Nine ladies dancing", "Ten lords a-leaping", 
        "Eleven pipers piping", "Twelve drummers drumming"];
     
    for (day_index, d) in days_of_christmas.iter().enumerate() {
        println!("On the {} day of Christmass", d);
        println! ("My true love gave to me");

        for gifts_index in (0..=day_index).rev(){
            if gifts_index == 0 && day_index >0{
                println! ("And {}", gifts_of_each_day [gifts_index]);

            }else{
                 println! ("{}", gifts_of_each_day [gifts_index]);

            }
           
        }

        println!();
        println!();
    }



    
}
