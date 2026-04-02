#[derive(Debug, Clone)]
pub struct FrameMetadata {
    pub width: u32,
    pub height: u32,
    pub stride: u32, 
    pub time_stamp: u64,

}
#[derive(Debug, Clone)]
pub struct RawFrame{
    pub data: Vec<u8>,
    pub meta: FrameMetadata,    
}
#[derive(Debug, Clone)] 
pub struct EncodedPacket {
    pub data: Vec<u8>,
    pub time_stamp: u64, 
    pub is_keyframe: bool,
}   
