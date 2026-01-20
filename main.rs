fn backwards_prime(start: u64, stop: u64) -> Vec<u64>
{
    let mut ans:Vec<u64> = Vec::new();
    
    for val in start..=stop
    {
        if is_prime(val) && val>11
        {
            if let Some(Value) = reverse_num(val)
            {
                if is_prime(Value) && Value != val
                {
                    ans.push(val);
                }
                
            }
        }
    }
    
    ans
    
}


fn is_prime(num: u64) -> bool
{
    if num < 2 { return false; }
    
    if num == 2 || num == 3 || num == 5
    {
        return true;
    }
    
    if num % 2 == 0 || num % 3 == 0 { return false; }
    
    let mut fact = 5;
    
    //let sqrt_num = (num as f64).sqrt() as u64;
    
    while fact * fact <= num
    {
        if num % fact == 0 || num % (fact + 2) == 0
        {
               
            return false;
        }
        fact += 6;
    }
    
    return true;
}


fn reverse_num(num: u64) -> Option<u64>
{
    let mut original_num: u64   = num;
    let mut reverse_number: u64 = 0;
    while original_num > 0 {
        // Safe check for overflow before multiplying by 10
        reverse_number = reverse_number.checked_mul(10)?
                                       .checked_add(original_num % 10)?;
        original_num /= 10;
    }
    Some(reverse_number)
}

// fn main()
// {
//    println!("{:?}", backwards_prime(1,100) );
// }
