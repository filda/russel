use std::ffi::c_long;

pub fn sort_bubble(numbers: Vec<c_long>) -> Vec<c_long> {
    let mut sorted: Vec<c_long> = numbers;

    let mut swapped: bool;

    loop {
        swapped = false;
        for i in 0..sorted.len().saturating_sub(1) {
            if sorted[i] > sorted[i + 1] {
                sorted.swap(i, i + 1);
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }

    sorted
}

#[cfg(test)]
mod tests {
    use crate::sort::sort_bubble;

    #[test]
    fn it_sorts() {
        let numbers = vec![5, 1, 3, 10, 2, 4];
        assert_eq!(sort_bubble(numbers), vec![1, 2, 3, 4, 5, 10]);
    }

    #[test]
    fn do_not_fail_on_empty() {
        let numbers = vec![];
        assert_eq!(sort_bubble(numbers), vec![]);
    }
}
