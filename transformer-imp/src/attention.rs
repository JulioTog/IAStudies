use crate::utils::Tensor2D;


pub fn scale_dot_product(query: &Tensor2D, key: &Tensor2D, values: &Tensor2D) -> Tensor2D {


    //primero calculo el producto punto entre query y key
    let mut dot_product = query.matmul(&key.transpose());
    println!("_____q dot k_____");
    dot_product.print_matrix();
    //obtengo el escalar 
    let scalar = 1.0/(query.get_cols() as f32).sqrt();
    println!(" obtengo scalar: {} ",scalar);
    //multiplico por el escalar y aplico softmax
    dot_product.mul_scalar(scalar);
    println!("_____soft_____");
    dot_product.print_matrix();

    //aplico softmax

    dot_product.softmax();
    dot_product.matmul(values)
}


#[test]
fn test_scaled_dot_product_attention_small() {
    let q = Tensor2D::new_from_vec(2, 2, vec![
            1.0, 0.0,  // fila 0
            0.0, 1.0,  // fila 1
        ]);

    let k = Tensor2D::new_from_vec(2, 2, vec![
            1.0, 0.0,
            0.0, 1.0,
        ]);

    let v = Tensor2D::new_from_vec(2, 2, vec![
            1.0, 2.0,
            3.0, 4.0,
        ]);

    let out = scale_dot_product(&q, &k, &v);

    let expected = vec![
        1.6604769, 2.6604769,
        2.3395231, 3.3395231,
    ];

    let eps = 1e-4;

    assert_eq!(out.get_rows(), 2);
    assert_eq!(out.get_cols(), 2);
    assert_eq!(out.data_len(), expected.len());

    for (i, (o, e)) in out.get_data().iter().zip(expected.iter()).enumerate() {
        assert!(
            (o - e).abs() < eps,
            "mismatch at index {}: got {}, expected {}",
            i,
            o,
            e
        );
    }
}