#include <windows.h>

static SERVICE_STATUS_HANDLE statusHandle=nullptr;
static SERVICE_STATUS status{};
static HANDLE stopEvent=nullptr;

static void ReportStatus(DWORD state,DWORD win32Exit=NO_ERROR,DWORD waitHint=0){
    status.dwServiceType=SERVICE_WIN32_OWN_PROCESS;
    status.dwCurrentState=state;
    status.dwWin32ExitCode=win32Exit;
    status.dwWaitHint=waitHint;
    status.dwControlsAccepted=(state==SERVICE_RUNNING)?SERVICE_ACCEPT_STOP|SERVICE_ACCEPT_SHUTDOWN:0;
    status.dwCheckPoint=(state==SERVICE_START_PENDING||state==SERVICE_STOP_PENDING)?1:0;
    if(statusHandle) SetServiceStatus(statusHandle,&status);
}
static DWORD WINAPI Handler(DWORD control,DWORD,LPVOID,LPVOID){
    if(control==SERVICE_CONTROL_STOP||control==SERVICE_CONTROL_SHUTDOWN){
        ReportStatus(SERVICE_STOP_PENDING,NO_ERROR,5000);
        if(stopEvent) SetEvent(stopEvent);
    } else if(control==SERVICE_CONTROL_INTERROGATE && statusHandle) SetServiceStatus(statusHandle,&status);
    return NO_ERROR;
}
static void WINAPI ServiceMain(DWORD,LPWSTR*){
    statusHandle=RegisterServiceCtrlHandlerExW(L"NovaDefenderService",Handler,nullptr);
    if(!statusHandle) return;
    stopEvent=CreateEventW(nullptr,TRUE,FALSE,nullptr);
    if(!stopEvent){ReportStatus(SERVICE_STOPPED,GetLastError());return;}
    // This service host is lifecycle-only; it deliberately does not claim protection.
    ReportStatus(SERVICE_RUNNING);
    WaitForSingleObject(stopEvent,INFINITE);
    CloseHandle(stopEvent); stopEvent=nullptr;
    ReportStatus(SERVICE_STOPPED);
}
int wmain(){
    SERVICE_TABLE_ENTRYW table[]={{const_cast<LPWSTR>(L"NovaDefenderService"),ServiceMain},{nullptr,nullptr}};
    if(!StartServiceCtrlDispatcherW(table)){
        DWORD error=GetLastError();
        if(error==ERROR_FAILED_SERVICE_CONTROLLER_CONNECT){
            MessageBoxW(nullptr,L"This executable is a Windows service host. Install and start it through the Service Control Manager; do not double-click it.",L"NOVA SHIELD",MB_OK|MB_ICONINFORMATION);
        }
        return (int)error;
    }
    return 0;
}
