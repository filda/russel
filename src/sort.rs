
#[must_use]
pub fn sort_bubble(mut numbers: Vec<i64>) -> Vec<i64> {
    let mut swapped: bool;

    loop {
        swapped = false;
        for i in 0..numbers.len().saturating_sub(1) {
            if numbers[i] > numbers[i + 1] {
                numbers.swap(i, i + 1);
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }

    numbers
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
