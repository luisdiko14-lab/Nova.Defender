#include <windows.h>
#include <string>

static constexpr wchar_t CLASS_NAME[] = L"NOVA_SHIELD_MAIN_WINDOW";
static HFONT titleFont = nullptr;

static void DrawTextLine(HDC dc, const wchar_t* text, int x, int y, COLORREF color, HFONT font = nullptr) {
    SetTextColor(dc, color);
    SetBkMode(dc, TRANSPARENT);
    auto old = font ? (HFONT)SelectObject(dc, font) : nullptr;
    TextOutW(dc, x, y, text, lstrlenW(text));
    if (old) SelectObject(dc, old);
}

static LRESULT CALLBACK WindowProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    switch (msg) {
    case WM_CREATE:
        titleFont = CreateFontW(34,0,0,0,FW_BOLD,FALSE,FALSE,FALSE,DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,CLIP_DEFAULT_PRECIS,CLEARTYPE_QUALITY,DEFAULT_PITCH,L"Segoe UI");
        return 0;
    case WM_PAINT: {
        PAINTSTRUCT ps{}; HDC dc = BeginPaint(hwnd, &ps);
        RECT r{}; GetClientRect(hwnd, &r);
        HBRUSH bg = CreateSolidBrush(RGB(8,14,25)); FillRect(dc, &r, bg); DeleteObject(bg);
        DrawTextLine(dc, L"NOVA SHIELD", 36, 30, RGB(75,174,255), titleFont);
        DrawTextLine(dc, L"WINDOWS SECURITY CENTER", 40, 82, RGB(155,175,198));
        RECT card{32,130,r.right-32,300}; HBRUSH panel=CreateSolidBrush(RGB(17,34,55));
        FillRect(dc,&card,panel); DeleteObject(panel);
        DrawTextLine(dc,L"Protection is not active",56,160,RGB(255,205,110));
        DrawTextLine(dc,L"The security service is not connected.",56,205,RGB(225,235,245));
        DrawTextLine(dc,L"This preview does not provide real-time antivirus protection.",56,235,RGB(180,195,215));
        DrawTextLine(dc,L"Security components",36,335,RGB(75,174,255));
        const wchar_t* rows[] = {
            L"Deep scanner                 Core prototype - manual only",
            L"Real-time protection         Not implemented",
            L"Firewall center              Not implemented",
            L"Network protection           Not implemented",
            L"Application security         Not implemented",
            L"Quarantine and history       Limited prototype",
            L"Emergency lockdown           Not implemented",
            L"Signed updates               Signing not configured"
        };
        int y=380;
        for (const auto* row : rows) { DrawTextLine(dc,row,44,y,RGB(205,218,235)); y+=34; }
        DrawTextLine(dc,L"Local-first | No telemetry | Protection status is never simulated",36,r.bottom-42,RGB(130,150,175));
        EndPaint(hwnd,&ps); return 0;
    }
    case WM_DESTROY:
        if (titleFont) { DeleteObject(titleFont); titleFont=nullptr; }
        PostQuitMessage(0); return 0;
    }
    return DefWindowProcW(hwnd,msg,wp,lp);
}

int WINAPI wWinMain(HINSTANCE instance, HINSTANCE, PWSTR, int show) {
    WNDCLASSEXW wc{sizeof(wc)}; wc.lpfnWndProc=WindowProc; wc.hInstance=instance;
    wc.hCursor=LoadCursorW(nullptr,IDC_ARROW); wc.hbrBackground=(HBRUSH)(COLOR_WINDOW+1);
    wc.lpszClassName=CLASS_NAME; wc.hIcon=LoadIconW(nullptr,IDI_APPLICATION);
    if (!RegisterClassExW(&wc)) {
        MessageBoxW(nullptr,L"Could not register the NOVA SHIELD window class.",L"NOVA SHIELD startup error",MB_ICONERROR);
        return 1;
    }
    HWND hwnd=CreateWindowExW(0,CLASS_NAME,L"NOVA SHIELD",WS_OVERLAPPEDWINDOW,
        CW_USEDEFAULT,CW_USEDEFAULT,1050,760,nullptr,nullptr,instance,nullptr);
    if (!hwnd) {
        MessageBoxW(nullptr,L"Could not create the NOVA SHIELD window.",L"NOVA SHIELD startup error",MB_ICONERROR);
        return 2;
    }
    ShowWindow(hwnd,show); UpdateWindow(hwnd);
    MSG msg{};
    while (GetMessageW(&msg,nullptr,0,0)>0) { TranslateMessage(&msg); DispatchMessageW(&msg); }
    return (int)msg.wParam;
}
