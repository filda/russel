use std::ffi::c_long;

pub fn sort_bubble(numbers: Vec<c_long>) -> Vec<c_long> {
    let mut sorted: Vec<c_long> = numbers;

    let mut number: c_long;

    let mut swapped: bool;

    loop {
        swapped = false;
        for i in 0..(sorted.len() - 1) {
            if sorted[i] > sorted[i + 1] {
                number = sorted[i];
                sorted[i] = sorted[i + 1];
                sorted[i + 1] = number;
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }

    // vec![numbers[0], numbers[1], numbers[2], numbers[3], numbers[4]]
    // println!("{:?}", sorted);
    sorted
}

#[cfg(test)]
mod tests {
    use crate::sort::sort_bubble;

    #[test]
    fn it_works() {
        let numbers = vec![5, 1, 3, 10, 2, 4];
        assert_eq!(sort_bubble(numbers), vec![1, 2, 3, 4, 5, 10]);
    }
}
