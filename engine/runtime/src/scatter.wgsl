// The shader half of scatter.rs. A test there compares the numbers.
fn scatter(seed:u32)->u32{
  var n=(seed^(seed>>14u))*0x99159863u;
  n=(n^(n>>14u))*0xc2a244bdu;
  return n^(n>>17u);
}
fn scatter_cell(cell:vec2<i32>)->u32{
  let n=bitcast<vec2<u32>>(cell);
  return scatter(n.x*0xeab58cb5u+n.y*0xb8d8f875u);
}
