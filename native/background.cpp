#include <windows.h>
#include <shellapi.h>

static constexpr UINT TRAY_MESSAGE = WM_APP + 1;
static constexpr UINT TRAY_ID = 1001;
static constexpr wchar_t CLASS_NAME[] = L"NOVA_SHIELD_TRAY_HOST";
static NOTIFYICONDATAW tray{};

static void RemoveTrayIcon() {
    if (tray.cbSize) Shell_NotifyIconW(NIM_DELETE,&tray);
    tray.cbSize=0;
}
static LRESULT CALLBACK TrayProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg==WM_CREATE) {
        tray={}; tray.cbSize=sizeof(tray); tray.hWnd=hwnd; tray.uID=TRAY_ID;
        tray.uFlags=NIF_MESSAGE|NIF_ICON|NIF_TIP; tray.uCallbackMessage=TRAY_MESSAGE;
        tray.hIcon=LoadIconW(nullptr,IDI_APPLICATION);
        lstrcpynW(tray.szTip,L"NOVA SHIELD - preview host (no active protection)",(sizeof(tray.szTip) / sizeof(tray.szTip[0])));
        if (!Shell_NotifyIconW(NIM_ADD,&tray)) {
            MessageBoxW(hwnd,L"Windows could not create the NOVA notification icon.",L"NOVA SHIELD",MB_ICONWARNING);
            PostQuitMessage(1);
        }
        return 0;
    }
    if (msg==TRAY_MESSAGE && (lp==WM_RBUTTONUP || lp==WM_CONTEXTMENU)) {
        POINT p{}; GetCursorPos(&p); SetForegroundWindow(hwnd);
        HMENU menu=CreatePopupMenu();
        AppendMenuW(menu,MF_STRING,1,L"About NOVA SHIELD");
        AppendMenuW(menu,MF_SEPARATOR,0,nullptr);
        AppendMenuW(menu,MF_STRING,2,L"Exit");
        int cmd=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_RIGHTBUTTON,p.x,p.y,0,hwnd,nullptr);
        DestroyMenu(menu);
        if(cmd==1) MessageBoxW(hwnd,L"Preview background host. Protection is not active.",L"NOVA SHIELD",MB_OK|MB_ICONINFORMATION);
        if(cmd==2) DestroyWindow(hwnd);
        return 0;
    }
    if(msg==WM_DESTROY){RemoveTrayIcon();PostQuitMessage(0);return 0;}
    return DefWindowProcW(hwnd,msg,wp,lp);
}
int WINAPI wWinMain(HINSTANCE instance,HINSTANCE,PWSTR,int){
    WNDCLASSEXW wc{sizeof(wc)}; wc.lpfnWndProc=TrayProc; wc.hInstance=instance;
    wc.lpszClassName=CLASS_NAME; wc.hIcon=LoadIconW(nullptr,IDI_APPLICATION);
    if(!RegisterClassExW(&wc)) return 1;
    HWND hwnd=CreateWindowExW(0,CLASS_NAME,L"NOVA SHIELD Background",0,0,0,0,0,
        HWND_MESSAGE,nullptr,instance,nullptr);
    if(!hwnd) return 2;
    MSG msg{}; while(GetMessageW(&msg,nullptr,0,0)>0){TranslateMessage(&msg);DispatchMessageW(&msg);}
    return (int)msg.wParam;
}
