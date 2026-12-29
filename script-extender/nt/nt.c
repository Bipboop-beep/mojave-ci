// The part of kernel32 and ntdll that is easiest as 32-bit code: exceptions, locks, heap, text, thread storage. The
// functions named h... are answered by the program (src/bridge/win.rs).
typedef unsigned int u32; typedef unsigned short u16; typedef unsigned char u8; typedef unsigned long long u64;
#define X __declspec(dllexport)
#define W __stdcall
#define H __declspec(dllimport)
H void hSleep(u32); H void hNap(u32); H u32 hTid(void); H u32 hSlot(void); H u32 hPages(u32); H u32 hPagesAt(void*,u32,u32); H void hUnhandled(void*, void*); H void hNote(const char*);
void* memset(void*d,int c,u32 n){u8*p=d;while(n--)*p++=c;return d;} void* memcpy(void*d,const void*s,u32 n){u8*p=d;const u8*q=s;while(n--)*p++=*q++;return d;}
// ---- exceptions ----
typedef struct Rec{u32 code,flags;struct Rec*next;void*at;u32 n;u32 info[15];}Rec;
typedef struct Reg{struct Reg*prev;u32(__cdecl*handler)(Rec*,struct Reg*,void*,void*);}Reg;
static inline Reg*top(void){Reg*r;__asm__("movl %%fs:0,%0":"=r"(r));return r;} static inline void settop(Reg*r){__asm__ volatile("movl %0,%%fs:0"::"r"(r));}
u32 __cdecl callh(Rec*r,Reg*f,void*c,void*d);
__asm__(".globl _callh\n_callh:\n pushl %ebp\n movl %esp,%ebp\n pushl %ebx\n pushl %esi\n pushl %edi\n pushl 20(%ebp)\n pushl 16(%ebp)\n pushl 12(%ebp)\n pushl 8(%ebp)\n movl 12(%ebp),%eax\n call *4(%eax)\n leal -12(%ebp),%esp\n popl %edi\n popl %esi\n popl %ebx\n popl %ebp\n ret\n");
u32 __cdecl dispatch(Rec*r,void*ctx){void*d=0;for(Reg*f=top();f&&f!=(Reg*)-1;f=f->prev){if(callh(r,f,ctx,&d)==0&&!(r->flags&1))return 1;}hUnhandled(r,ctx);return 0;}
X void W RaiseException(u32 code,u32 flags,u32 n,const u32*a){Rec r;u8 ctx[0x2cc];memset(&r,0,sizeof r);memset(ctx,0,sizeof ctx);*(u32*)ctx=0x10007;r.code=code;r.flags=flags&1;r.at=__builtin_return_address(0);if(a){r.n=n>15?15:n;for(u32 i=0;i<r.n;i++)r.info[i]=a[i];}dispatch(&r,ctx);}
void __cdecl unwind(Reg*end,Rec*r){Rec own;u8 ctx[0x2cc];memset(ctx,0,sizeof ctx);*(u32*)ctx=0x10007;if(!r){memset(&own,0,sizeof own);own.code=0xC0000027;r=&own;}r->flags|=2;if(!end)r->flags|=4;void*d=0;for(Reg*f=top();f&&f!=(Reg*)-1&&f!=end;){Reg*p=f->prev;callh(r,f,ctx,&d);settop(p);f=p;}}
__asm__(".globl _RtlUnwind@16\n_RtlUnwind@16:\n pushl %ebp\n movl %esp,%ebp\n pushl %ebx\n pushl %esi\n pushl %edi\n pushl 16(%ebp)\n pushl 8(%ebp)\n call _unwind\n addl $8,%esp\n movl 20(%ebp),%eax\n popl %edi\n popl %esi\n popl %ebx\n popl %ebp\n ret $16\n .section .drectve\n .ascii \" -export:RtlUnwind@16\"\n .text\n");
// A fault in the code: the host puts the record and context on the stack and comes here.
X void __cdecl nt_fault(Rec*r,void*ctx){dispatch(r,ctx);hUnhandled(r,ctx);}
X u32 W UnhandledExceptionFilter(void*p){return 0;} X u32 W SetUnhandledExceptionFilter(void*p){return 0;}
// ---- locks: threads run side by side, so a word that two of them change is changed by one locked instruction. Other
// locks than sections wait by looking again, soon at first, then every millisecond. ----
#define CAS(p,o,n) __sync_bool_compare_and_swap((p),(o),(n))
#define SWAP(p,v) __sync_lock_test_and_set((p),(v)) /* xchg: a full barrier here */
#define NOW(p) (*(volatile __typeof__(*(p))*)(p))
static void nap(u32*n){hNap(++*n);}
typedef struct{void*dbg;int lock;int rec;u32 own;void*sem;u32 spin;}CS;
static u32 csdbg[16];
/* a section is the engine's own, by its address: game and plugins take the same ones */
H void hInitSection(CS*); H void hDeleteSection(CS*); H void hEnterSection(CS*); H u32 hTrySection(CS*); H void hLeaveSection(CS*);
X void W InitializeCriticalSection(CS*c){memset(c,0,24);c->dbg=csdbg;c->lock=-1;hInitSection(c);} X u32 W InitializeCriticalSectionAndSpinCount(CS*c,u32 n){InitializeCriticalSection(c);return 1;} X u32 W InitializeCriticalSectionEx(CS*c,u32 n,u32 f){InitializeCriticalSection(c);return 1;}
X void W DeleteCriticalSection(CS*c){hDeleteSection(c);} X u32 W TryEnterCriticalSection(CS*c){return hTrySection(c);}
X void W EnterCriticalSection(CS*c){hEnterSection(c);} X void W LeaveCriticalSection(CS*c){hLeaveSection(c);}
X void W InitializeSRWLock(int*l){*l=0;} X u32 W TryAcquireSRWLockExclusive(int*l){return CAS(l,0,-1);} X u32 W TryAcquireSRWLockShared(int*l){for(;;){int v=NOW(l);if(v<0)return 0;if(CAS(l,v,v+1))return 1;}}
X void W AcquireSRWLockExclusive(int*l){for(u32 n=0;!TryAcquireSRWLockExclusive(l);)nap(&n);} X void W AcquireSRWLockShared(int*l){for(u32 n=0;!TryAcquireSRWLockShared(l);)nap(&n);} X void W ReleaseSRWLockExclusive(int*l){SWAP(l,0);} X void W ReleaseSRWLockShared(int*l){__sync_fetch_and_sub(l,1);}
X void W InitializeConditionVariable(void*c){} X void W WakeAllConditionVariable(void*c){} X void W WakeConditionVariable(void*c){}
X u32 W SleepConditionVariableSRW(void*c,int*l,u32 ms,u32 f){if(f&1)ReleaseSRWLockShared(l);else ReleaseSRWLockExclusive(l);hSleep(1);if(f&1)AcquireSRWLockShared(l);else AcquireSRWLockExclusive(l);return 1;}
X u32 W SleepConditionVariableCS(void*c,CS*l,u32 ms){LeaveCriticalSection(l);hSleep(1);EnterCriticalSection(l);return 1;}
X u32 W WaitOnAddress(void*a,void*b,u32 n,u32 ms){hSleep(1);return 1;} X void W WakeByAddressSingle(void*a){} X void W WakeByAddressAll(void*a){}
X u32 W InitOnceExecuteOnce(u32*o,u32(W*f)(u32*,void*,void**),void*p,void**c){/* 0: not done, 1: a thread is at it, 2: done */for(u32 n=0;;nap(&n)){if(NOW(o)==2)return 1;if(CAS(o,0,1)){u32 r=f(o,p,c);SWAP(o,r?2:0);return r;}}}
X void W InitializeSListHead(u32*h){h[0]=h[1]=0;} X void* W InterlockedFlushSList(u32*h){return(void*)SWAP(h,0);} X void* W InterlockedPushEntrySList(u32*h,u32*e){u32 o;do{o=NOW(h);e[0]=o;}while(!CAS(h,o,(u32)e));return(void*)o;}
X u32 W InterlockedIncrement(u32*p){return __sync_add_and_fetch(p,1);} X u32 W InterlockedDecrement(u32*p){return __sync_sub_and_fetch(p,1);} X u32 W InterlockedExchange(u32*p,u32 v){return SWAP(p,v);} X u32 W InterlockedCompareExchange(u32*p,u32 v,u32 c){return __sync_val_compare_and_swap(p,c,v);} X u32 W InterlockedExchangeAdd(u32*p,u32 v){return __sync_fetch_and_add(p,v);}
X void W FlushProcessWriteBuffers(void){}
// ---- thread storage and last error ----
static u32 fls[256][512],err[256],fn=1; /* as many as THREADS in x86.rs */
/* thread storage is the engine's own, through the exe's imports: game and plugins share the numbers */
X u32 W TlsAlloc(void){return (*(u32 (W**)(void))0xfdf048)();} X u32 W TlsFree(u32 i){return (*(u32 (W**)(u32))0xfdf050)(i);} X u32 W TlsGetValue(u32 i){return (*(u32 (W**)(u32))0xfdf044)(i);} X u32 W TlsSetValue(u32 i,u32 v){return (*(u32 (W**)(u32,u32))0xfdf04c)(i,v);}
X u32 W FlsAlloc(void*cb){return __sync_fetch_and_add(&fn,1);} X u32 W FlsFree(u32 i){return 1;} X u32 W FlsGetValue(u32 i){return i<512?fls[hSlot()][i]:0;} X u32 W FlsGetValue2(u32 i){return FlsGetValue(i);} X u32 W FlsSetValue(u32 i,u32 v){if(i<512)fls[hSlot()][i]=v;return 1;}
X u32 W GetLastError(void){return err[hSlot()];} X void W SetLastError(u32 v){err[hSlot()]=v;} X u32 W IsThreadAFiber(void){return 0;}
// ---- heap: size classes with free lists, under one lock that is never held across a call of the program ----
static u32 *freel[128];static u8*cur;static u32 left,busy;
static void hold(void){for(u32 n=0;SWAP(&busy,1);)nap(&n);} static void let(void){SWAP(&busy,0);}
static u32 cls(u32 n,u32*sz){n=(n+31)&~15u;if(n<=1024){*sz=n;return n/16;}u32 c=65,s=1280;while(s<n){s+=s/4+15&~15u;c++;}*sz=s;return c;}
static void*al(u32 n,int z){u32 sz,c=cls(n,&sz);u32*p;if(c>=128){hNote("heap: block too large");return 0;}hold();if(freel[c]){p=freel[c];freel[c]=(u32*)p[2];}else{if(sz>left){let();u32 g=sz>0x100000?sz:0x100000;u8*m=(u8*)hPages(g);if(!m)return 0;hold();cur=m;left=g;}p=(u32*)cur;cur+=sz;left-=sz;}let();p[0]=n;p[1]=0xa110c8ed;p[3]=c;if(z)memset(p+4,0,n);return p+4;}
static void fr(void*v){if(!v)return;u32*p=(u32*)v-4;hold();if(p[1]!=0xa110c8ed){let();hNote("heap: free of a block not from here");return;}p[1]=0xdead;p[2]=(u32)freel[p[3]];freel[p[3]]=p;let();}
X u32 W GetProcessHeap(void){return 0x1234;} X u32 W HeapCreate(u32 a,u32 b,u32 c){return 0x1234;} X u32 W HeapDestroy(u32 h){return 1;} X void*W HeapAlloc(u32 h,u32 f,u32 n){return al(n,f&8);} X u32 W HeapFree(u32 h,u32 f,void*p){fr(p);return 1;} X u32 W HeapSize(u32 h,u32 f,void*p){return((u32*)p)[-4];}
X void*W HeapReAlloc(u32 h,u32 f,void*p,u32 n){if(!p)return al(n,f&8);u32 o=((u32*)p)[-4],sz;if(cls(n,&sz)==((u32*)p)[-1]){((u32*)p)[-4]=n;if((f&8)&&n>o)memset((u8*)p+o,0,n-o);return p;}if(f&16)return 0;u8*q=al(n,f&8);if(q){memcpy(q,p,o<n?o:n);fr(p);}return q;}
X u32 W HeapValidate(u32 h,u32 f,void*p){return 1;} X u32 W HeapCompact(u32 h,u32 f){return 0x100000;} X u32 W HeapQueryInformation(u32 h,u32 c,void*p,u32 n,u32*r){return 0;} X u32 W HeapSetInformation(u32 h,u32 c,void*p,u32 n){return 1;}
X void*W GlobalAlloc(u32 f,u32 n){return al(n,f&0x40);} X void*W GlobalFree(void*p){fr(p);return 0;} X void*W GlobalLock(void*p){return p;} X u32 W GlobalUnlock(void*p){return 1;} X void*W LocalAlloc(u32 f,u32 n){return al(n,f&0x40);} X void*W LocalFree(void*p){fr(p);return 0;}
X void*W VirtualAlloc(void*a,u32 n,u32 t,u32 p){if(a){u32 r=hPagesAt(a,n,t);if(!r)SetLastError(487);return(void*)r;}return(void*)hPages(n);}
X void*__cdecl nt_alloc(u32 n){return al(n,1);}
// ---- text (Latin-1 and UTF-8, as code page 1252 for plain text) ----
X u32 W GetACP(void){return 1252;} X u32 W GetOEMCP(void){return 437;} X u32 W IsValidCodePage(u32 c){return c==1252||c==65001||c==437;} X u32 W AreFileApisANSI(void){return 1;} X u32 W GetConsoleCP(void){return 437;} X u32 W GetConsoleOutputCP(void){return 437;}
X u32 W GetCPInfo(u32 c,u32*i){memset(i,0,20);i[0]=c==65001?4:1;((u8*)i)[4]='?';return 1;}
X u32 W MultiByteToWideChar(u32 cp,u32 f,const u8*s,int n,u16*d,int room){u32 k=0;if(n<0){n=0;while(s[n])n++;n++;}for(int i=0;i<n;i++){u32 c=s[i];if(cp==65001&&c>=0xc0){int m=c>=0xf0?3:c>=0xe0?2:1;c&=0x3f>>m;while(m--&&i+1<n)c=c<<6|(s[++i]&0x3f);}if(room){if((int)k>=room){SetLastError(122);return 0;}d[k]=c;}k++;}return k;}
X u32 W WideCharToMultiByte(u32 cp,u32 f,const u16*s,int n,u8*d,int room,void*def,u32*used){u32 k=0;if(used)*used=0;if(n<0){n=0;while(s[n])n++;n++;}for(int i=0;i<n;i++){u32 c=s[i];u8 b[3];int m=1;b[0]=c;if(cp==65001&&c>=0x80){if(c<0x800){b[0]=0xc0|c>>6;b[1]=0x80|(c&63);m=2;}else{b[0]=0xe0|c>>12;b[1]=0x80|(c>>6&63);b[2]=0x80|(c&63);m=3;}}else if(c>0xff)b[0]='?';if(room){if((int)k+m>room){SetLastError(122);return 0;}for(int j=0;j<m;j++)d[k+j]=b[j];}k+=m;}return k;}
static u32 up(u32 c){return(c>='a'&&c<='z')||(c>=0xe0&&c<=0xfe&&c!=0xf7)?c-32:c;} static u32 lo(u32 c){return(c>='A'&&c<='Z')||(c>=0xc0&&c<=0xde&&c!=0xd7)?c+32:c;}
static u16 ct(u32 c){u16 t=0;if(c<32||c==127)t|=0x20;if(c>=9&&c<=13||c==32||c==0xa0)t|=8;if(c==9||c==32||c==0xa0)t|=0x40;if(c>='0'&&c<='9')t|=0x84;if((c|32)>='a'&&(c|32)<='f'&&c<128)t|=0x80;if(up(c)!=c)t|=0x102;if(lo(c)!=c)t|=0x101;if(c>32&&c<127&&!(t&0x107))t|=0x10;return t|0x200;}
X u32 W GetStringTypeW(u32 k,const u16*s,int n,u16*o){if(n<0){n=0;while(s[n])n++;n++;}for(int i=0;i<n;i++)o[i]=k==1?ct(s[i]):0;return 1;}
X u32 W GetStringTypeExA(u32 l,u32 k,const u8*s,int n,u16*o){if(n<0){n=0;while(s[n])n++;n++;}for(int i=0;i<n;i++)o[i]=k==1?ct(s[i]):0;return 1;}
X u32 W LCMapStringW(u32 l,u32 f,const u16*s,int n,u16*d,int room){if(n<0){n=0;while(s[n])n++;n++;}if(f&0x400){if(room){u8*b=(u8*)d;for(int i=0;i<n&&i<room;i++)b[i]=s[i];}return n;}if(room){if(room<n){SetLastError(122);return 0;}for(int i=0;i<n;i++)d[i]=f&0x200?up(s[i]):f&0x100?lo(s[i]):s[i];}return n;}
X u32 W LCMapStringEx(const u16*l,u32 f,const u16*s,int n,u16*d,int room,void*v,void*r,u32 h){return LCMapStringW(0,f,s,n,d,room);}
X u32 W LCMapStringA(u32 l,u32 f,const u8*s,int n,u8*d,int room){if(n<0){n=0;while(s[n])n++;n++;}if(room){if(room<n){SetLastError(122);return 0;}for(int i=0;i<n;i++)d[i]=f&0x200?up(s[i]):f&0x100?lo(s[i]):s[i];}return n;}
X u32 W CompareStringW(u32 l,u32 f,const u16*a,int n,const u16*b,int m){if(n<0){n=0;while(a[n])n++;}if(m<0){m=0;while(b[m])m++;}for(int i=0;i<n&&i<m;i++){u32 x=lo(a[i]),y=lo(b[i]);if(x!=y)return x<y?1:3;}if(n!=m)return n<m?1:3;if(!(f&1))for(int i=0;i<n;i++)if(a[i]!=b[i])return a[i]>b[i]?1:3;return 2;}
X u32 W CompareStringEx(const u16*l,u32 f,const u16*a,int n,const u16*b,int m,void*v,void*r,u32 p){return CompareStringW(0,f,a,n,b,m);}
X u32 W CompareStringA(u32 l,u32 f,const u8*a,int n,const u8*b,int m){if(n<0){n=0;while(a[n])n++;}if(m<0){m=0;while(b[m])m++;}for(int i=0;i<n&&i<m;i++){u32 x=lo(a[i]),y=lo(b[i]);if(x!=y)return x<y?1:3;}if(n!=m)return n<m?1:3;return 2;}
X int W lstrcmpW(const u16*a,const u16*b){return(int)CompareStringW(0,0,a,-1,b,-1)-2;} X int W lstrcmpiA(const u8*a,const u8*b){return(int)CompareStringA(0,1,a,-1,b,-1)-2;}
static int puts16(const char*t,u16*d,int n){int k=0;while(t[k])k++;k++;if(n){if(n<k)return 0;for(int i=0;i<k;i++)d[i]=(u8)t[i];}return k;}
static const char*li(u32 t){switch(t&0xffff){case 0xe:return".";case 0xf:return",";case 0x10:return"3;0";case 0x1004:return"1252";case 0xb:return"437";case 0x59:return"en";case 0x5a:return"US";case 0x5c:return"en-US";case 0x1001:return"English";case 0x1002:return"United States";case 3:return"ENU";case 0x14:return"$";case 1:return"0409";case 0x28:return"AM";case 0x29:return"PM";}return"";}
X int W GetLocaleInfoW(u32 l,u32 t,u16*d,int n){if(t&0x20000000){if(n>=2){u32 v=(t&0xffff)==0x1004?1252:(t&0xffff)==0xb?437:(t&0xffff)==1?0x409:0;*(u32*)d=v;}return 2;}return puts16(li(t),d,n);} X int W GetLocaleInfoEx(const u16*l,u32 t,u16*d,int n){return GetLocaleInfoW(0,t,d,n);}
X int W GetLocaleInfoA(u32 l,u32 t,char*d,int n){const char*s=li(t);int k=0;while(s[k])k++;k++;if(n){if(n<k)return 0;memcpy(d,s,k);}return k;}
X u32 W GetUserDefaultLCID(void){return 0x409;} X u32 W GetUserDefaultLocaleName(u16*d,int n){return puts16("en-US",d,n);} X u32 W LocaleNameToLCID(void*n,u32 f){return 0x409;} X u32 W IsValidLocale(u32 l,u32 f){return 1;} X u32 W IsValidLocaleName(void*n){return 1;} X u32 W EnumSystemLocalesW(void*p,u32 f){return 1;} X u32 W EnumSystemLocalesA(void*p,u32 f){return 1;} X u32 W EnumSystemLocalesEx(void*p,u32 f,u32 l,void*r){return 1;}
X u32 W IsBadReadPtr(void*p,u32 n){return p==0;} X u32 W IsBadStringPtrA(void*p,u32 n){return p==0;} X u32 W IsBadStringPtrW(void*p,u32 n){return p==0;}
// ---- process facts ----
static u16 env[4],cmdw[]={'F','a','l','l','o','u','t','N','V','.','e','x','e',0};
X u16*W GetEnvironmentStringsW(void){return env;} X char*W GetEnvironmentStringsA(void){return(char*)env;} X u32 W FreeEnvironmentStringsW(void*p){return 1;} X u32 W FreeEnvironmentStringsA(void*p){return 1;} X u32 W GetEnvironmentVariableW(void*n,void*d,u32 k){SetLastError(203);return 0;} X u32 W GetEnvironmentVariableA(void*n,void*d,u32 k){SetLastError(203);return 0;} X u32 W SetEnvironmentVariableW(void*n,void*v){return 1;}
X u16*W GetCommandLineW(void){return cmdw;} X const char*W GetCommandLineA(void){return"FalloutNV.exe";} X void W GetStartupInfoW(u32*p){memset(p,0,68);p[0]=68;} X void W GetStartupInfoA(u32*p){memset(p,0,68);p[0]=68;}
X u32 W GetStdHandle(u32 n){return 0;} X u32 W SetStdHandle(u32 n,u32 h){return 1;} X u32 W GetConsoleMode(u32 h,u32*m){return 0;} X u32 W SetConsoleMode(u32 h,u32 m){return 0;} X u32 W AttachConsole(u32 p){return 0;} X u32 W AllocConsole(void){return 0;} X u32 W SetConsoleCtrlHandler(void*p,u32 a){return 1;}
X u32 W IsDebuggerPresent(void){return 0;} X void W DebugBreak(void){hNote("DebugBreak");} X u32 W IsProcessorFeaturePresent(u32 f){return f==3||f==6||f==8||f==10||f==13;} X u32 W GetCurrentProcess(void){return-1;} X u32 W GetCurrentThread(void){return-2;} X u32 W GetCurrentThreadId(void){return hTid();} X u32 W GetCurrentProcessId(void){return 0x1f4;} X u32 W GetCurrentProcessorNumber(void){return 0;}
X void*W EncodePointer(void*p){return p;} X void*W DecodePointer(void*p){return p;} X u32 W DisableThreadLibraryCalls(u32 m){return 1;} X u32 W FlushInstructionCache(u32 h,void*a,u32 n){return 1;} X u32 W SetHandleCount(u32 n){return n;} X u32 W SetErrorMode(u32 m){return 0;} X u32 W SwitchToThread(void){hSleep(0);return 1;}
X void W GetSystemInfo(u32*p){memset(p,0,36);p[1]=0x1000;p[2]=0x10000;p[3]=0x7ffeffff;p[4]=0xff;p[5]=8;p[6]=586;p[7]=0x10000;} X void W GetNativeSystemInfo(u32*p){GetSystemInfo(p);} X u32 W GetVersionExW(u32*p){p[1]=10;p[2]=0;p[3]=19045;p[4]=2;return 1;} X u32 W GetVersionExA(u32*p){return GetVersionExW(p);} X u64 W VerSetConditionMask(u64 m,u32 t,u8 c){return m;} X u32 W VerifyVersionInfoW(void*p,u32 t,u64 m){return 1;}
X u32 W GetTimeZoneInformation(u8*p){memset(p,0,172);return 0;} X u32 W RtlCaptureStackBackTrace(u32 a,u32 b,void*c,void*d){return 0;} X u32 W SetThreadDescription(u32 h,void*n){return 0;} X u32 W timeBeginPeriod(u32 n){return 0;} X u32 W timeEndPeriod(u32 n){return 0;}
X u32 __cdecl __wine_dbg_get_channel_flags(void*c){return 0;} X int __cdecl __wine_dbg_header(u32 a,void*b,void*c){return-1;} X int __cdecl __wine_dbg_output(const char*s){return 0;} X const char*__cdecl __wine_dbg_strdup(const char*s){return s;}
// ---- imagehlp on a file image in memory ----
X void*W ImageRvaToVa(u8*nt,u8*base,u32 rva,void**last){u16 n=*(u16*)(nt+6);u8*s=nt+24+*(u16*)(nt+20);for(u32 i=0;i<n;i++,s+=40){u32 v=*(u32*)(s+12),z=*(u32*)(s+16);if(rva>=v&&rva<v+z)return base+*(u32*)(s+20)+rva-v;}return 0;}
X void*W ImageDirectoryEntryToData(u8*base,u8 mapped,u16 dir,u32*size){u8*nt=base+*(u32*)(base+60);u32*d=(u32*)(nt+24+96+8*dir);*size=d[1];if(!d[0])return 0;return mapped?base+d[0]:ImageRvaToVa(nt,base,d[0],0);}
u32 W entry(u32 a,u32 b,u32 c){return 1;}
// ---- ntdll pieces the runtime uses ----
X void W RtlInitializeBitMap(u32*m,u32*b,u32 n){m[0]=n;m[1]=(u32)b;} X void W RtlSetBits(u32*m,u32 a,u32 n){u32*b=(u32*)m[1];for(;n--;a++)b[a/32]|=1u<<(a&31);}
X u8 W RtlAreBitsSet(u32*m,u32 a,u32 n){u32*b=(u32*)m[1];if(!n)return 0;for(;n--;a++)if(a>=m[0]||!(b[a/32]>>(a&31)&1))return 0;return 1;} X u8 W RtlAreBitsClear(u32*m,u32 a,u32 n){u32*b=(u32*)m[1];if(!n)return 0;for(;n--;a++)if(a>=m[0]||(b[a/32]>>(a&31)&1))return 0;return 1;}
H void hNow(u64*); X u32 W NtQuerySystemTime(u64*t){hNow(t);return 0;} X u8 W RtlTimeToSecondsSince1970(const u64*t,u32*s){u64 v=*t-116444736000000000ull;u32 hi=v>>32,lo=v,q,r=0;
 // 64/32 division by hand (no compiler library)
 u64 q64=0,rem=0;for(int i=63;i>=0;i--){rem=rem<<1|(v>>i&1);if(rem>=10000000){rem-=10000000;q64|=1ull<<i;}}*s=q64;return 1;}
