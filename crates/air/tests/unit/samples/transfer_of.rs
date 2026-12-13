//! `samples::transfer_of`: for every shape, N real inputs of 1000 + 10·i, all but 5
//! per other output to the first, fee 3: honest, with a statement of that shape.

use orbinum_air::samples::transfer_of;
use orbinum_air::transfer::Shape;

#[test]
fn it_is_an_honest_full_transfer_of_every_shape() {
    for shape in Shape::ALL {
        let w = transfer_of(shape);
        assert_eq!(w.shape(), Ok(shape));
        assert!(w.inputs.iter().all(|x| x.value >= 1000));
        assert!(w.outputs[1..].iter().all(|o| o.value == 5));
        let ins: u128 = w.inputs.iter().map(|x| x.value).sum();
        let outs: u128 = w.outputs.iter().map(|o| o.value).sum();
        assert_eq!(ins, outs + w.fee);
        assert_eq!(w.statement().unwrap().shape(), Ok(shape));
    }
}
