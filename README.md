# CodeWars-Backwards-Read-Primes-6-kyu---Passed
Backwards-read-primes are primes that when read backwards in base 10 (from right to left) are a different prime. (This rules out primes which are palindromes.)

Examples:

13 17 31 37 71 73
13 is such because it's prime and read from right to left writes 31 which is prime too. Same for the others.

Task
Find all Backwards-read-primes between two positive given numbers (both inclusive), the second one always being greater than or equal to the first one. The resulting array or the resulting string will be ordered following the natural order of the prime numbers.

Examples (in general form):
(start = 2, end = 100) => [13, 17, 31, 37, 71, 73, 79, 97] 
(start = 9900, end = 10000) => [9923, 9931, 9941, 9967]
(start = 501, end = 599) => []
See "Sample Tests" for your language.

Notes
Forth: Return only the first backwards-read prime between start and end or 0 if you don't find any
Ruby: Don't use the Prime class, it's disabled.


TEST CASES:
fn testing(start: u64, stop: u64, exp: Vec<u64>) -> () {
    assert_eq!(backwards_prime(start, stop), exp)
}

#[test]
fn tests_backwards_prime() {

    let a = vec![13, 17, 31, 37, 71, 73, 79, 97];
    testing(1, 100, a);
    let a = vec![13, 17, 31];
    testing(1, 31, a);
    let a = vec![107, 113, 149, 157, 167, 179, 199];
    testing(101, 199, a);
    let a = vec![311, 337, 347, 359, 389];
    testing(301, 399, a);
    let a = vec![];
    testing(501, 599, a);
    let a = vec![701, 709, 733, 739, 743, 751, 761, 769];
    testing(701, 799, a);
    let a = vec![1009, 1021, 1031, 1033, 1061, 1069, 1091, 1097];
    testing(1001, 1099, a);
    let a = vec![1103, 1109, 1151, 1153, 1181, 1193, 1201, 1213, 1217, 1223, 1229, 1231, 1237, 1249, 1259, 1279, 1283];
    testing(1099, 1299, a);
    let a = vec![9923, 9931, 9941, 9967];
    testing(9900, 10000, a);
    
    let a = vec![7027, 7043, 7057];
    testing(7000, 7100, a);
    let a = vec![70001, 70009, 70061, 70079, 70121, 70141, 70163, 70241];
    testing(70000, 70245, a);
    let a = vec![70489, 70529, 70573, 70589];
    testing(70485, 70600, a);
    let a = vec![];
    testing(60000, 70000, a);
    let a = vec![109537, 109579, 109583, 109609, 109663];
    testing(109500, 109700, a);
    let a = vec![1095047, 1095209, 1095319, 1095403];
    testing(1095000, 1095403, a);
    let a = vec![107, 113, 149, 157, 167, 179, 199, 311, 337, 347, 359, 389];
    testing(100, 403, a);
    let a = vec![];
    testing(400, 503, a);
    let a = vec![7048519, 7048579];
    testing(7048500, 7048600, a);
    let a = vec![1048571, 1048583];
    testing(1048500, 1048600, a);
    let a = vec![1000033, 1000037, 1000039];
    testing(1000001, 1000100, a);
    let a = vec![700000031];
    testing(700000008, 700000050, a);

}
