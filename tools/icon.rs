// A flat cyan seven in a 100 by 100 transparent square. Render to premultiplied
// coverage at each native resolution, then store straight-alpha BGRA in the ICO.
fn inside(x:f64,y:f64)->bool {
    ((14.0..86.0).contains(&x) && (7.0..25.0).contains(&y)) ||
    ((25.0..94.0).contains(&y) && (64.0..86.0).contains(&(x+(y-25.0)*0.5)))
}
fn main(){
    let mut ico=vec![0,0,1,0,8,0];
    let mut data=vec![];
    for n in [16usize,20,24,32,48,64,128,256]{
        let stride=n.div_ceil(32)*4;
        let len=40+4*n*n+stride*n;
        ico.extend([n as u8,n as u8,0,0,1,0,32,0]);
        ico.extend((len as u32).to_le_bytes());
        ico.extend(((6+8*16+data.len()) as u32).to_le_bytes());
        for v in [40,n as u32,2*n as u32,0x200001,0,(4*n*n) as u32,0,0,0,0]{data.extend(v.to_le_bytes())}
        let mut mask=vec![0;stride*n];
        for row in 0..n{for x in 0..n{
            let sample=|v:usize,sub:usize|100.0*(v as f64+(sub as f64+0.5)/8.0)/n as f64;
            let count=(0..64).filter(|i|inside(sample(x,i%8),sample(n-1-row,i/8))).count();
            if count==0{mask[row*stride+x/8]|=128>>(x%8);data.extend([0;4]);}
            else{data.extend([255,217,0,((count*255+32)/64) as u8]);}
        }}
        data.extend(mask);
    }
    ico.extend(data);
    std::fs::write("assets/7arf.ico",ico).unwrap()
}
