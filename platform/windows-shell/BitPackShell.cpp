// The Explorer extension only builds a menu and launches BitPack. Archive work
// stays in the Rust app, outside Explorer's menu-construction path.
#include <windows.h>
#include <shobjidl.h>
#include <shlwapi.h>
#include <wrl.h>
#include <algorithm>
#include <atomic>
#include <cwctype>
#include <new>
#include <string>
#include <vector>

using namespace Microsoft::WRL;
static HMODULE moduleHandle;
static std::atomic<long> objects{0};
static std::atomic<long> locks{0};
// Keep this CLSID in sync with AppxManifest.xml.
static const CLSID commandId = {0x3a190653, 0x238b, 0x468d, {0x97, 0x72, 0x82, 0x5a, 0xbd, 0xf4, 0xf1, 0x06}};
enum class Action { Root, Open, ExtractDialog, ExtractFolder, ExtractHere };

struct ObjectLifetime {
    ObjectLifetime() { ++objects; }
    ~ObjectLifetime() { --objects; }
};
template <typename F> HRESULT guarded(F callback) noexcept {
    try { return callback(); }
    catch (const std::bad_alloc&) { return E_OUTOFMEMORY; }
    catch (...) { return E_FAIL; }
}
static std::wstring lower(std::wstring text) {
    std::transform(text.begin(), text.end(), text.begin(), [](wchar_t c) { return static_cast<wchar_t>(towlower(c)); });
    return text;
}
static bool endsWith(const std::wstring& text, const std::wstring& suffix) {
    return text.size() >= suffix.size() && text.compare(text.size() - suffix.size(), suffix.size(), suffix) == 0;
}
static const std::vector<std::wstring> suffixes = {
    L".tar.gz", L".tar.bz2", L".tar.xz", L".tar.zst", L".tar.lz4", L".zip", L".7z", L".tar", L".tgz",
    L".tbz2", L".tbz", L".txz", L".gzip", L".gz", L".bz2", L".xz",
    L".jar", L".war", L".apk", L".epub", L".cbz", L".zst", L".tzst", L".lz4"
};
static bool supported(const std::wstring& path) {
    auto text = lower(path);
    return std::any_of(suffixes.begin(), suffixes.end(), [&](const auto& suffix) { return endsWith(text, suffix); });
}
static std::wstring folderName(const std::wstring& path) {
    auto name = path.substr(path.find_last_of(L"\\/") + 1);
    const auto text = lower(name);
    for (const auto& suffix : suffixes) {
        if (endsWith(text, suffix)) { name.resize(name.size() - suffix.size()); break; }
    }
    while (!name.empty() && (name.back() == L'.' || name.back() == L' ')) name.pop_back();
    return name.empty() ? L"Extracted" : name;
}
// Windows command-line quoting, including backslashes before a closing quote.
// There is no cmd.exe / PowerShell interpreter in the launch path.
static std::wstring quote(const std::wstring& value) {
    std::wstring result = L"\"";
    size_t slashes = 0;
    for (wchar_t c : value) {
        if (c == L'\\') { ++slashes; continue; }
        result.append(slashes * (c == L'"' ? 2 : 1), L'\\');
        slashes = 0;
        if (c == L'"') result += L'\\';
        result += c;
    }
    result.append(slashes * 2, L'\\');
    return result + L'"';
}
static std::wstring executable() {
    std::wstring path(32768, L'\0');
    const DWORD length = GetModuleFileNameW(moduleHandle, path.data(), static_cast<DWORD>(path.size()));
    if (length == 0 || length >= path.size()) return {};
    path.resize(length);
    return path.substr(0, path.find_last_of(L"\\/") + 1) + L"bitpack.exe";
}
static HRESULT selectedPath(IShellItemArray* items, std::wstring& path) {
    if (!items) return E_INVALIDARG;
    DWORD count = 0;
    HRESULT hr = items->GetCount(&count);
    if (FAILED(hr) || count != 1) return E_INVALIDARG;
    ComPtr<IShellItem> item;
    hr = items->GetItemAt(0, &item);
    if (FAILED(hr)) return hr;
    SFGAOF attributes = 0;
    hr = item->GetAttributes(SFGAO_FOLDER | SFGAO_FILESYSTEM | SFGAO_STREAM, &attributes);
    // Windows exposes supported archives as browsable folders AND streams.
    // Keep physical directories hidden while accepting those archive files.
    if (FAILED(hr) || !(attributes & SFGAO_FILESYSTEM)
        || ((attributes & SFGAO_FOLDER) && !(attributes & SFGAO_STREAM))) return E_INVALIDARG;
    PWSTR value = nullptr;
    hr = item->GetDisplayName(SIGDN_FILESYSPATH, &value);
    if (FAILED(hr)) return hr;
    // Own the COM allocation even if constructing the string throws.
    struct FreePath { PWSTR value; ~FreePath() { CoTaskMemFree(value); } } owned{value};
    path = value;
    return supported(path) ? S_OK : E_INVALIDARG;
}

class Command;
class CommandEnumerator final : public RuntimeClass<RuntimeClassFlags<ClassicCom>, IEnumExplorerCommand> {
    ObjectLifetime lifetime;
    std::vector<ComPtr<IExplorerCommand>> commands;
    ULONG position = 0;
public:
    CommandEnumerator(std::vector<ComPtr<IExplorerCommand>> values, ULONG start = 0) : commands(std::move(values)), position(start) {}
    IFACEMETHODIMP Next(ULONG count, IExplorerCommand** output, ULONG* fetched) override {
        if (!output || (!fetched && count != 1)) return E_POINTER;
        if (fetched) *fetched = 0;
        ULONG copied = 0;
        for (; copied < count && position < commands.size(); ++copied, ++position) {
            output[copied] = commands[position].Get();
            output[copied]->AddRef();
        }
        if (fetched) *fetched = copied;
        return copied == count ? S_OK : S_FALSE;
    }
    IFACEMETHODIMP Skip(ULONG count) override {
        const auto remaining = static_cast<ULONG>(commands.size()) - position;
        position += (std::min)(count, remaining);
        return count <= remaining ? S_OK : S_FALSE;
    }
    IFACEMETHODIMP Reset() override { position = 0; return S_OK; }
    IFACEMETHODIMP Clone(IEnumExplorerCommand** output) override {
        if (!output) return E_POINTER;
        *output = nullptr;
        return guarded([&]() -> HRESULT {
            auto clone = Make<CommandEnumerator>(commands, position);
            return clone ? clone.CopyTo(output) : E_OUTOFMEMORY;
        });
    }
};

class Command final : public RuntimeClass<RuntimeClassFlags<ClassicCom>, IExplorerCommand> {
    ObjectLifetime lifetime;
    Action action;
public:
    explicit Command(Action selectedAction) : action(selectedAction) {}
    IFACEMETHODIMP GetTitle(IShellItemArray* items, PWSTR* output) override {
        if (!output) return E_POINTER;
        *output = nullptr;
        return guarded([&]() -> HRESULT {
            std::wstring title;
            switch (action) {
            case Action::Root: title = L"BitPack"; break;
            case Action::Open: title = L"Open with BitPack"; break;
            case Action::ExtractDialog: title = L"Extract files..."; break;
            case Action::ExtractHere: title = L"Extract Here"; break;
            case Action::ExtractFolder: {
                std::wstring path;
                title = SUCCEEDED(selectedPath(items, path)) ? L"Extract to \"" + folderName(path) + L"\\\"" : L"Extract to archive folder";
                break;
            }
            }
            return SHStrDupW(title.c_str(), output);
        });
    }
    IFACEMETHODIMP GetIcon(IShellItemArray*, PWSTR* output) override {
        if (!output) return E_POINTER;
        *output = nullptr;
        return guarded([&]() -> HRESULT { return SHStrDupW((L"\"" + executable() + L"\",0").c_str(), output); });
    }
    IFACEMETHODIMP GetToolTip(IShellItemArray*, PWSTR* output) override {
        if (!output) return E_POINTER;
        *output = nullptr;
        return E_NOTIMPL;
    }
    IFACEMETHODIMP GetCanonicalName(GUID* output) override {
        if (!output) return E_POINTER;
        *output = commandId;
        output->Data1 += static_cast<ULONG>(action);
        return S_OK;
    }
    IFACEMETHODIMP GetState(IShellItemArray* items, BOOL, EXPCMDSTATE* output) override {
        if (!output) return E_POINTER;
        *output = ECS_HIDDEN;
        return guarded([&]() -> HRESULT {
            std::wstring path;
            if (SUCCEEDED(selectedPath(items, path))) *output = ECS_ENABLED;
            return S_OK;
        });
    }
    IFACEMETHODIMP Invoke(IShellItemArray* items, IBindCtx*) override {
        return guarded([&]() -> HRESULT {
            std::wstring path;
            HRESULT hr = selectedPath(items, path);
            if (FAILED(hr)) return hr;
            const wchar_t* verb = nullptr;
            switch (action) {
            case Action::Open: verb = L"open"; break;
            case Action::ExtractDialog: verb = L"extract-dialog"; break;
            case Action::ExtractFolder: verb = L"extract-folder"; break;
            case Action::ExtractHere: verb = L"extract-here"; break;
            default: return E_NOTIMPL;
            }
            const auto app = executable();
            if (app.empty()) return E_FAIL;
            auto arguments = quote(app) + L" --shell-action " + verb + L" -- " + quote(path);
            STARTUPINFOW startup{sizeof(startup)};
            PROCESS_INFORMATION process{};
            if (!CreateProcessW(app.c_str(), arguments.data(), nullptr, nullptr, FALSE, 0, nullptr, nullptr, &startup, &process)) {
                const auto error = GetLastError();
                MessageBoxW(nullptr, L"BitPack could not start. Reinstall the BitPack Explorer integration from its current application folder.", L"BitPack", MB_OK | MB_ICONERROR);
                return HRESULT_FROM_WIN32(error);
            }
            CloseHandle(process.hThread);
            CloseHandle(process.hProcess);
            return S_OK;
        });
    }
    IFACEMETHODIMP GetFlags(EXPCMDFLAGS* output) override {
        if (!output) return E_POINTER;
        *output = action == Action::Root ? ECF_HASSUBCOMMANDS : ECF_DEFAULT;
        return S_OK;
    }
    IFACEMETHODIMP EnumSubCommands(IEnumExplorerCommand** output) override {
        if (!output) return E_POINTER;
        *output = nullptr;
        if (action != Action::Root) return E_NOTIMPL;
        return guarded([&]() -> HRESULT {
            std::vector<ComPtr<IExplorerCommand>> children;
            for (auto child : {Action::Open, Action::ExtractDialog, Action::ExtractFolder, Action::ExtractHere}) {
                auto command = Make<Command>(child);
                if (!command) return E_OUTOFMEMORY;
                children.push_back(command);
            }
            auto enumerator = Make<CommandEnumerator>(std::move(children));
            return enumerator ? enumerator.CopyTo(output) : E_OUTOFMEMORY;
        });
    }
};

class Factory final : public RuntimeClass<RuntimeClassFlags<ClassicCom>, IClassFactory> {
    ObjectLifetime lifetime;
public:
    IFACEMETHODIMP CreateInstance(IUnknown* outer, REFIID iid, void** output) override {
        if (!output) return E_POINTER;
        *output = nullptr;
        if (outer) return CLASS_E_NOAGGREGATION;
        auto command = Make<Command>(Action::Root);
        return command ? command.CopyTo(iid, output) : E_OUTOFMEMORY;
    }
    IFACEMETHODIMP LockServer(BOOL lock) override { if (lock) ++locks; else --locks; return S_OK; }
};
extern "C" HRESULT __stdcall DllGetClassObject(REFCLSID clsid, REFIID iid, void** output) {
    if (!output) return E_POINTER;
    *output = nullptr;
    if (clsid != commandId) return CLASS_E_CLASSNOTAVAILABLE;
    auto factory = Make<Factory>();
    return factory ? factory.CopyTo(iid, output) : E_OUTOFMEMORY;
}
extern "C" HRESULT __stdcall DllCanUnloadNow() { return objects == 0 && locks == 0 ? S_OK : S_FALSE; }
BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) { moduleHandle = instance; DisableThreadLibraryCalls(instance); }
    return TRUE;
}

#ifdef BITPACK_SHELL_TEST
#include <cassert>
#include <iostream>
int wmain() {
    assert(quote(L"C:\\files & notes\\a.zip") == L"\"C:\\files & notes\\a.zip\"");
    assert(quote(L"C:\\ending\\") == L"\"C:\\ending\\\\\"");
    assert(folderName(L"C:\\My.files.TAR.GZ") == L"My.files");
    assert(folderName(L"C:\\.zip") == L"Extracted");
    assert(supported(L"C:\\Archive.7Z") && supported(L"a.tar.xz") && !supported(L"file.rar"));
    {
        auto command = Make<Command>(Action::Root);
        EXPCMDSTATE state = ECS_ENABLED;
        assert(command->GetState(nullptr, FALSE, &state) == S_OK && state == ECS_HIDDEN);
        ComPtr<IEnumExplorerCommand> children;
        assert(command->EnumSubCommands(&children) == S_OK);
        ULONG count = 0;
        IExplorerCommand* values[4]{};
        assert(children->Next(4, values, &count) == S_OK && count == 4);
        const wchar_t* titles[] = {L"Open with BitPack", L"Extract files...", L"Extract to archive folder", L"Extract Here"};
        for (ULONG i = 0; i < count; ++i) {
            PWSTR title = nullptr;
            assert(values[i]->GetTitle(nullptr, &title) == S_OK);
            assert(std::wstring(title) == titles[i]);
            CoTaskMemFree(title);
            values[i]->Release();
        }
        assert(children->Skip(1) == S_FALSE);
        assert(children->Reset() == S_OK);
        ComPtr<IEnumExplorerCommand> clone;
        assert(children->Clone(&clone) == S_OK);
        assert(clone->Skip(4) == S_OK);
        assert(SUCCEEDED(CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED)));
        {
            wchar_t temporary[MAX_PATH]{};
            wchar_t filename[MAX_PATH]{};
            assert(GetTempPathW(MAX_PATH, temporary) > 0);
            assert(GetTempFileNameW(temporary, L"bpk", 0, filename) != 0);
            const auto archivePath = std::wstring(filename) + L".tar.gz";
            assert(MoveFileW(filename, archivePath.c_str()));
            ComPtr<IShellItem> item;
            assert(SUCCEEDED(SHCreateItemFromParsingName(archivePath.c_str(), nullptr, IID_PPV_ARGS(&item))));
            ComPtr<IShellItemArray> items;
            assert(SUCCEEDED(SHCreateShellItemArrayFromShellItem(item.Get(), IID_PPV_ARGS(&items))));
            assert(command->GetState(items.Get(), FALSE, &state) == S_OK && state == ECS_ENABLED);
            auto extractFolder = Make<Command>(Action::ExtractFolder);
            PWSTR title = nullptr;
            assert(extractFolder->GetTitle(items.Get(), &title) == S_OK);
            assert(std::wstring(title) == L"Extract to \"" + folderName(archivePath) + L"\\\"");
            CoTaskMemFree(title);
            assert(DeleteFileW(archivePath.c_str()));
        }
        CoUninitialize();
    }
    assert(DllCanUnloadNow() == S_OK);
    std::wcout << L"Shell menu, enumeration, filtering, quoting and lifetime tests passed.\n";
}
#endif
