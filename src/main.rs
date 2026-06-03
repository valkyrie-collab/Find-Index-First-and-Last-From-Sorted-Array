use std::{
    io::{
        self,
        Write,
    }
};

fn binary_search(arr: &[i32], target: i32, idx_arr: &mut [i32], left: i32, right: i32) {
    if left > right {
        return;
    }

    if arr[left as usize] == target && arr[right as usize] == target {
        idx_arr[0] = if idx_arr[0] > left {left} else {idx_arr[0]};
        idx_arr[1] = if idx_arr[1] < right {right} else {idx_arr[1]};
        return;
    }

    let mid: i32 = left + (right - left) / 2;

    if arr[mid as usize] == target {
        idx_arr[0] = if idx_arr[0] > mid {mid} else {idx_arr[0]};
        binary_search(arr, target, idx_arr, left, mid - 1);
        idx_arr[1] = if idx_arr[1] < mid {mid} else {idx_arr[1]};
        binary_search(arr, target, idx_arr, mid + 1, right);
    } else if arr[mid as usize] > target {
        binary_search(arr, target, idx_arr, left, mid - 1);
    } else if arr[mid as usize] < target {
        binary_search(arr, target, idx_arr, mid + 1, right);
    }

}

fn get_indexes(arr: &[i32], target: i32) -> Vec<i32> {
    let mut idx_arr: Vec<i32> = vec![i32::MAX, i32::MIN];
    binary_search(arr, target, &mut idx_arr, 0, (arr.len() - 1) as i32);

    // idx_arr
    if idx_arr[0] == i32::MAX {

        if idx_arr[1] == i32::MIN {
            vec![-1, -1]
        } else {
            idx_arr[0] = idx_arr[1];
            idx_arr
        }

    } else {

        if idx_arr[1] == i32::MIN {
            idx_arr[1] = idx_arr[0];
            idx_arr
        } else {
            idx_arr
        }

    }

}
fn get_through_constant(arr: &[i32], target: i32) -> Vec<i32> {
    let size: usize = arr.len();

    if size == 0 {
        return vec![-1, -1];
    }

    if size == 1 {
        return if arr[0] == target {vec![0, 0]} else {vec![-1, -1]};
    }

    if size == 2 {
        let idx_arr: Vec<i32>;

        if arr[0] == target {
            idx_arr = if arr[1] == target {vec![0, 1]} else {vec![0, 0]};
        } else if arr[1] == target {
            idx_arr = vec![1, 1];
        } else {
            idx_arr = vec![-1, -1];
        }

        return idx_arr;
    }

    if arr[0] == target && arr[size - 1] == target {
        return vec![0, (size - 1) as i32];
    }

    let idx_arr: Vec<i32> = get_indexes(&arr, target);

    idx_arr
}

fn main() {
    let mut buf: String = String::new();

    print!("Enter the size of arr:");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut buf).unwrap();

    let size: usize = if let Ok(x) = buf.trim().parse() {x} else {0};
    let mut arr: Vec<i32> = vec![0; size];

    println!("Enter the elements of array below: ");

    for x in 0..size {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();
        arr[x] = if let Ok(xi) = buf.trim().parse() {xi} else {0};
    }

    buf.clear();

    print!("Enter the target: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut buf).unwrap();

    let target: i32 = if let Ok(x) = buf.trim().parse() {x} else {0};

    // let arr: Vec<i32> = vec![1, 2, 3];
    // let target: i32 = 1;
    let idx_arr: Vec<i32> = get_through_constant(&arr, target);
    println!("{:?}", idx_arr);
}
