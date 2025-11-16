
//implementacion de Tensores 2D 
//Porque un Tensor2D y no un vector de vectores?
//porqeu el vector guarda en heap de manera fragmentada (cada fila en un lugar distinto de memoria)
//En cambio generando el struct Tensor2D, se guarda en el heap de manera contigua (todas las filas juntas)

pub struct Tensor2D {
 rows: usize,
 cols: usize,
 data: Vec<f32>,
}

impl Tensor2D {
    pub fn new(rows: usize, cols: usize) -> Tensor2D {
        Self {
            rows,
            cols,
            data: vec![0.0; rows * cols],            
        }
    }

    pub fn new_rand(rows: usize, cols: usize) -> Tensor2D {
        
        let data: Vec<f32> = (0..rows*cols).map(|_| rand::random::<f32>()).collect();

        Self {
            rows,
            cols,
            data,            
        }
    }
    pub fn print_matrix(&self){
        let lenght = self.rows * self.cols;

        for i  in 0..lenght{
            if i%&self.cols == 0 {
                println!("");
                print!(" {} ",&self.data[i])}
            else{
                print!(" {} ", &self.data[i])
            }

        }
    }
}



