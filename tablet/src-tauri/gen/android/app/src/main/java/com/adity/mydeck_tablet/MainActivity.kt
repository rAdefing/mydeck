package com.adity.mydeck_tablet

import android.os.Bundle
import androidx.activity.enableEdgeToEdge
import android.webkit.JavascriptInterface
import android.webkit.WebView
class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }
 override fun onWebViewCreate(webView: WebView) {
   webView.addJavascriptInterface(object {
     @JavascriptInterface
     fun open(name: String) {
       packageManager.getLaunchIntentForPackage(name)?.let { startActivity(it) }
     }
   }, "Tablet")
 }
}
