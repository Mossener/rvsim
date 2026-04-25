//! 内存管理

/// 内存区域
#[derive(Debug, Clone)]
pub struct MemoryRegion {
    pub start: u64,
    pub size: usize,
    pub data: Vec<u8>,
}

impl MemoryRegion {
    pub fn new(start: u64, size: usize) -> Self {
        Self {
            start,
            size,
            data: vec![0; size],
        }
    }

    pub fn contains(&self, addr: u64) -> bool {
        addr >= self.start && addr < self.start + self.size as u64
    }

    pub fn get_offset(&self, addr: u64) -> usize {
        (addr - self.start) as usize
    }
}

/// MMIO 设备接口
pub trait MmioDevice: std::fmt::Debug {
    fn read8(&self, addr: u64) -> Result<u8, String>;
    fn write8(&mut self, addr: u64, value: u8) -> Result<(), String>;
}

/// 简单内存系统
#[derive(Debug)]
pub struct Memory {
    ram: MemoryRegion,
}

impl Memory {
    pub fn new(size: usize) -> Self {
        Self {
            ram: MemoryRegion::new(0x8000_0000, size),
        }
    }

    /// 加载程序到内存
    pub fn load(&mut self, address: u64, data: &[u8]) {
        let offset = self.ram.get_offset(address);
        let end = (offset + data.len()).min(self.ram.size);
        self.ram.data[offset..end].copy_from_slice(&data[..end - offset]);
    }

    /// 读取 8 位
    pub fn read8(&self, addr: u64) -> Result<u8, String> {
        if self.ram.contains(addr) {
            Ok(self.ram.data[self.ram.get_offset(addr)])
        } else {
            Err(format!("读取无效地址: 0x{:016x}", addr))
        }
    }

    /// 读取 16 位 (小端)
    pub fn read16(&self, addr: u64) -> Result<u16, String> {
        let lo = self.read8(addr)? as u16;
        let hi = self.read8(addr + 1)? as u16;
        Ok(lo | (hi << 8))
    }

    /// 读取 32 位 (小端)
    pub fn read32(&self, addr: u64) -> Result<u32, String> {
        let b0 = self.read8(addr)? as u32;
        let b1 = self.read8(addr + 1)? as u32;
        let b2 = self.read8(addr + 2)? as u32;
        let b3 = self.read8(addr + 3)? as u32;
        Ok(b0 | (b1 << 8) | (b2 << 16) | (b3 << 24))
    }

    /// 读取 64 位 (小端)
    pub fn read64(&self, addr: u64) -> Result<u64, String> {
        let mut result: u64 = 0;
        for i in 0..8 {
            result |= (self.read8(addr + i)? as u64) << (i * 8);
        }
        Ok(result)
    }

    /// 写入 8 位
    pub fn write8(&mut self, addr: u64, value: u8) -> Result<(), String> {
        let in_range = addr >= self.ram.start && addr < self.ram.start + self.ram.size as u64;
        if in_range {
            let offset = (addr - self.ram.start) as usize;
            self.ram.data[offset] = value;
            Ok(())
        } else {
            Err(format!("写入无效地址: 0x{:016x}", addr))
        }
    }

    /// 写入 16 位 (小端)
    pub fn write16(&mut self, addr: u64, value: u16) -> Result<(), String> {
        self.write8(addr, (value & 0xFF) as u8)?;
        self.write8(addr + 1, ((value >> 8) & 0xFF) as u8)?;
        Ok(())
    }

    /// 写入 32 位 (小端)
    pub fn write32(&mut self, addr: u64, value: u32) -> Result<(), String> {
        for i in 0..4 {
            self.write8(addr + i, ((value >> (i * 8)) & 0xFF) as u8)?;
        }
        Ok(())
    }

    /// 写入 64 位 (小端)
    pub fn write64(&mut self, addr: u64, value: u64) -> Result<(), String> {
        for i in 0..8 {
            let byte = ((value >> (i * 8)) & 0xFF) as u8;
            self.write8(addr + i, byte)?;
        }
        Ok(())
    }

    /// 读取一片内存
    pub fn read_slice(&self, addr: u64, len: usize) -> Result<Vec<u8>, String> {
        let mut result = Vec::with_capacity(len);
        for i in 0..len {
            result.push(self.read8(addr + i as u64)?);
        }
        Ok(result)
    }
}
