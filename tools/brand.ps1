# Embed the native water mark at six sizes.
param([Parameter(Mandatory)][string]$File)
$ErrorActionPreference='Stop'
if(-not ('RunnerResources' -as [type])){
Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.IO;
public static class RunnerResources{
 [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)] static extern IntPtr BeginUpdateResource(string path,bool clear);
 [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)] static extern bool UpdateResource(IntPtr h,IntPtr type,IntPtr name,ushort lang,byte[] bytes,uint size);
 [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)] static extern bool EndUpdateResource(IntPtr h,bool discard);
 static void Put(IntPtr h,int type,int name,byte[] bytes){
 if(!UpdateResource(h,(IntPtr)type,(IntPtr)name,0,bytes,(uint)bytes.Length))throw new System.ComponentModel.Win32Exception();
 }
 public static void Add(string path, byte[] pixels){
 var h=BeginUpdateResource(path,false);
 if(h==IntPtr.Zero)throw new System.ComponentModel.Win32Exception();
 bool failed=true;
 try{
 int[] sizes={16,24,32,48,64,128};
 var g=new BinaryWriter(new MemoryStream());
 g.Write((short)0);g.Write((short)1);g.Write((short)sizes.Length);
 short id=0;
 foreach(int n in sizes){
 id++;
 var b=new BinaryWriter(new MemoryStream());
 b.Write(40);b.Write(n);b.Write(n*2);b.Write((short)1);b.Write((short)32);b.Write(new byte[24]);
 for(int j=n-1;j>=0;j--)for(int i=0;i<n;i++){
 int k=4*(((j*256+128)/n)*256+(i*256+128)/n);
 b.Write(pixels[k+2]); b.Write(pixels[k+1]); b.Write(pixels[k]); b.Write(pixels[k+3]);
 }
 b.Write(new byte[((n+31)/32)*4*n]);
 byte[] bytes=((MemoryStream)b.BaseStream).ToArray();Put(h,3,id,bytes);
 g.Write((byte)n);g.Write((byte)n);g.Write((short)0);g.Write((short)1);g.Write((short)32);g.Write(bytes.Length);g.Write(id);
 }
 Put(h,14,1,((MemoryStream)g.BaseStream).ToArray());failed=false;
 }finally{if(!EndUpdateResource(h,failed))throw new System.ComponentModel.Win32Exception();}
 }
}
"@
}
[RunnerResources]::Add((Resolve-Path -LiteralPath $File).Path,[IO.File]::ReadAllBytes((Join-Path $PSScriptRoot "../assets/water.rgba")))
