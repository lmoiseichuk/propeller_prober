#!/usr/bin/env python3
# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
"""JavaScriptCore through ctypes: a JavaScript engine for checking the pages' scripts on a host
that has the library (WebKitGTK's) but no JavaScript executable."""
import ctypes

_jsc = ctypes.CDLL("libjavascriptcoregtk-4.1.so.0")
_p = ctypes.c_void_p
_jsc.JSGlobalContextCreate.restype = _p
_jsc.JSGlobalContextCreate.argtypes = [_p]
_jsc.JSGlobalContextRelease.argtypes = [_p]
_jsc.JSStringCreateWithUTF8CString.restype = _p
_jsc.JSStringCreateWithUTF8CString.argtypes = [ctypes.c_char_p]
_jsc.JSStringRelease.argtypes = [_p]
_jsc.JSEvaluateScript.restype = _p
_jsc.JSEvaluateScript.argtypes = [_p, _p, _p, _p, ctypes.c_int, ctypes.POINTER(_p)]
_jsc.JSValueToStringCopy.restype = _p
_jsc.JSValueToStringCopy.argtypes = [_p, _p, ctypes.POINTER(_p)]
_jsc.JSStringGetMaximumUTF8CStringSize.restype = ctypes.c_size_t
_jsc.JSStringGetMaximumUTF8CStringSize.argtypes = [_p]
_jsc.JSStringGetUTF8CString.restype = ctypes.c_size_t
_jsc.JSStringGetUTF8CString.argtypes = [_p, ctypes.c_char_p, ctypes.c_size_t]


class Context:
    def __init__(self):
        self.context = _jsc.JSGlobalContextCreate(None)

    def _text(self, value):
        string = _jsc.JSValueToStringCopy(self.context, value, None)
        size = _jsc.JSStringGetMaximumUTF8CStringSize(string)
        buffer = ctypes.create_string_buffer(size)
        _jsc.JSStringGetUTF8CString(string, buffer, size)
        _jsc.JSStringRelease(string)
        return buffer.value.decode("utf-8")

    def evaluate(self, source, name="script"):
        script = _jsc.JSStringCreateWithUTF8CString(source.encode("utf-8"))
        url = _jsc.JSStringCreateWithUTF8CString(name.encode("utf-8"))
        exception = _p()
        value = _jsc.JSEvaluateScript(self.context, script, None, url, 1, ctypes.byref(exception))
        _jsc.JSStringRelease(script)
        _jsc.JSStringRelease(url)
        if exception.value:
            raise RuntimeError(self._text(exception.value))
        return self._text(value)
