fn permutation(n: u64, r: u64) -> u64{
    if r> n{
       return 0;
  }
    (n-r+1..=n).product()
}


fn main() {
    let sample = 20;
    let order_size  = 5;
    let perm = permutation(sample, order_size);
    println!("From {} people you can order {} people into {} groups", sample
, order_size, perm);
}
