//! `samples::transfer`: two real inputs of 70 and 30 become 90 and 9 with a fee of 1:
//! an honest 2 → 2 transfer with a statement.

use orbinum_air::samples::transfer;
use orbinum_air::transfer::Shape;

#[test]
fn it_is_an_honest_two_to_two_transfer() {
    let w = transfer();
    assert_eq!(w.shape(), Ok(Shape::N2));
    let values: Vec<u128> = w.inputs.iter().map(|x| x.value).collect();
    assert_eq!(values, [70, 30]);
    assert_eq!(
        w.outputs.iter().map(|o| o.value).collect::<Vec<_>>(),
        [90, 9]
    );
    assert_eq!(w.fee, 1);
    assert!(w.raw().is_ok());
    assert_eq!(w.statement().unwrap().shape(), Ok(Shape::N2));
}
