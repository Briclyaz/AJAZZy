using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Net.Sockets;
using System.Reflection;
using System.Text;
using System.Threading;
using System.Windows.Forms;
using Microsoft.Win32;

namespace Ak820Portable
{
    internal static class Program
    {
        private const int PreferredPort = 5180;
        private static readonly Dictionary<string, byte[]> Resources =
            new Dictionary<string, byte[]>(StringComparer.OrdinalIgnoreCase);
        private static volatile bool _running = true;

        [STAThread]
        private static int Main()
        {
            LoadEmbeddedResources();

            if (!Resources.ContainsKey("index.html"))
            {
                MessageBox.Show(
                    "Embedded application assets (index.html) are missing from this executable.",
                    "AK820 Web Driver",
                    MessageBoxButtons.OK,
                    MessageBoxIcon.Error);
                return 1;
            }

            string browserPath = FindBrowserExecutable();
            if (string.IsNullOrEmpty(browserPath))
            {
                MessageBox.Show(
                    "Google Chrome or Microsoft Edge is required to run AK820 Web Driver (WebHID API support).\n\n" +
                    "Please install Google Chrome or Microsoft Edge and try again.",
                    "AK820 Web Driver - Browser Required",
                    MessageBoxButtons.OK,
                    MessageBoxIcon.Warning);
                return 1;
            }

            TcpListener listener = StartListener(PreferredPort);
            if (listener == null)
            {
                MessageBox.Show(
                    "Failed to start local HTTP server on 127.0.0.1.",
                    "AK820 Web Driver",
                    MessageBoxButtons.OK,
                    MessageBoxIcon.Error);
                return 1;
            }

            int port = ((IPEndPoint)listener.LocalEndpoint).Port;

            Thread serverThread = new Thread(delegate() { AcceptLoop(listener); });
            serverThread.IsBackground = true;
            serverThread.Start();

            string localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            string profileDir = Path.Combine(Path.Combine(localAppData, "AK820-WebDriver"), "profile");
            try
            {
                Directory.CreateDirectory(profileDir);
            }
            catch
            {
                // Best-effort; browser will create or fail gracefully.
            }

            string url = string.Format("http://127.0.0.1:{0}/", port);
            string arguments = string.Format(
                "--app={0} --user-data-dir=\"{1}\" --no-first-run --no-default-browser-check",
                url,
                profileDir);

            Process browserProc = null;
            try
            {
                ProcessStartInfo psi = new ProcessStartInfo();
                psi.FileName = browserPath;
                psi.Arguments = arguments;
                psi.UseShellExecute = false;
                browserProc = Process.Start(psi);

                if (browserProc != null)
                {
                    browserProc.WaitForExit();
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(
                    "Failed to launch browser:\n" + ex.Message,
                    "AK820 Web Driver",
                    MessageBoxButtons.OK,
                    MessageBoxIcon.Error);
                return 1;
            }
            finally
            {
                _running = false;
                try { listener.Stop(); } catch { }
                if (browserProc != null)
                {
                    try { browserProc.Dispose(); } catch { }
                }
            }

            return 0;
        }

        private static void LoadEmbeddedResources()
        {
            Assembly asm = Assembly.GetExecutingAssembly();
            string[] names = asm.GetManifestResourceNames();
            for (int i = 0; i < names.Length; i++)
            {
                string name = names[i];
                using (Stream stream = asm.GetManifestResourceStream(name))
                {
                    if (stream == null) continue;
                    byte[] data = new byte[stream.Length];
                    int offset = 0;
                    while (offset < data.Length)
                    {
                        int read = stream.Read(data, offset, data.Length - offset);
                        if (read <= 0) break;
                        offset += read;
                    }
                    string normalized = name.Replace('\\', '/').TrimStart('/');
                    Resources[normalized] = data;
                }
            }
        }

        private static TcpListener StartListener(int preferredPort)
        {
            try
            {
                TcpListener primary = new TcpListener(IPAddress.Loopback, preferredPort);
                primary.Start();
                return primary;
            }
            catch
            {
                try
                {
                    TcpListener fallback = new TcpListener(IPAddress.Loopback, 0);
                    fallback.Start();
                    return fallback;
                }
                catch
                {
                    return null;
                }
            }
        }

        private static void AcceptLoop(TcpListener listener)
        {
            while (_running)
            {
                try
                {
                    TcpClient client = listener.AcceptTcpClient();
                    ThreadPool.QueueUserWorkItem(HandleClient, client);
                }
                catch
                {
                    if (!_running) break;
                }
            }
        }

        private static void HandleClient(object state)
        {
            TcpClient client = (TcpClient)state;
            try
            {
                client.ReceiveTimeout = 5000;
                client.SendTimeout = 10000;
                using (NetworkStream stream = client.GetStream())
                {
                    string requestLine = ReadHttpRequestLine(stream);
                    if (string.IsNullOrEmpty(requestLine))
                    {
                        return;
                    }

                    string[] parts = requestLine.Split(' ');
                    if (parts.Length < 2)
                    {
                        SendResponse(stream, "400 Bad Request", "text/plain; charset=utf-8", new byte[0], false);
                        return;
                    }

                    string method = parts[0].ToUpperInvariant();
                    string rawTarget = parts[1];

                    if (method != "GET" && method != "HEAD")
                    {
                        SendResponse(stream, "405 Method Not Allowed", "text/plain; charset=utf-8", new byte[0], false);
                        return;
                    }

                    int queryIdx = rawTarget.IndexOf('?');
                    if (queryIdx >= 0)
                    {
                        rawTarget = rawTarget.Substring(0, queryIdx);
                    }

                    string relPath = Uri.UnescapeDataString(rawTarget).TrimStart('/');
                    if (string.IsNullOrEmpty(relPath))
                    {
                        relPath = "index.html";
                    }

                    byte[] payload;
                    if (!Resources.TryGetValue(relPath, out payload))
                    {
                        if (relPath.IndexOf('.') < 0 && Resources.TryGetValue("index.html", out payload))
                        {
                            relPath = "index.html";
                        }
                        else
                        {
                            byte[] notFound = Encoding.UTF8.GetBytes("Not Found");
                            SendResponse(stream, "404 Not Found", "text/plain; charset=utf-8", notFound, method == "HEAD");
                            return;
                        }
                    }

                    string contentType = GetContentType(relPath);
                    SendResponse(stream, "200 OK", contentType, payload, method == "HEAD");
                }
            }
            catch
            {
                // Ignore client disconnect or socket errors.
            }
            finally
            {
                try { client.Close(); } catch { }
            }
        }

        private static string ReadHttpRequestLine(NetworkStream stream)
        {
            byte[] buffer = new byte[4096];
            int total = 0;
            while (total < buffer.Length)
            {
                int read = stream.Read(buffer, total, buffer.Length - total);
                if (read <= 0) break;
                total += read;

                string text = Encoding.ASCII.GetString(buffer, 0, total);
                int headerEnd = text.IndexOf("\r\n\r\n", StringComparison.Ordinal);
                if (headerEnd >= 0)
                {
                    int lineEnd = text.IndexOf("\r\n", StringComparison.Ordinal);
                    return lineEnd >= 0 ? text.Substring(0, lineEnd) : text;
                }
            }
            return null;
        }

        private static void SendResponse(NetworkStream stream, string status, string contentType, byte[] body, bool headOnly)
        {
            StringBuilder headers = new StringBuilder();
            headers.Append("HTTP/1.1 ").Append(status).Append("\r\n");
            headers.Append("Content-Type: ").Append(contentType).Append("\r\n");
            headers.Append("Content-Length: ").Append(body.Length).Append("\r\n");
            headers.Append("Cache-Control: no-cache\r\n");
            headers.Append("Connection: close\r\n\r\n");

            byte[] headerBytes = Encoding.ASCII.GetBytes(headers.ToString());
            stream.Write(headerBytes, 0, headerBytes.Length);
            if (!headOnly && body.Length > 0)
            {
                stream.Write(body, 0, body.Length);
            }
            stream.Flush();
        }

        private static string GetContentType(string path)
        {
            string ext = Path.GetExtension(path);
            if (string.IsNullOrEmpty(ext)) return "application/octet-stream";

            switch (ext.ToLowerInvariant())
            {
                case ".html":
                case ".htm":
                    return "text/html; charset=utf-8";
                case ".js":
                case ".mjs":
                    return "application/javascript; charset=utf-8";
                case ".css":
                    return "text/css; charset=utf-8";
                case ".svg":
                    return "image/svg+xml";
                case ".png":
                    return "image/png";
                case ".jpg":
                case ".jpeg":
                    return "image/jpeg";
                case ".ico":
                    return "image/x-icon";
                case ".json":
                    return "application/json; charset=utf-8";
                case ".txt":
                    return "text/plain; charset=utf-8";
                case ".xml":
                    return "application/xml; charset=utf-8";
                case ".wasm":
                    return "application/wasm";
                case ".woff2":
                    return "font/woff2";
                case ".woff":
                    return "font/woff";
                default:
                    return "application/octet-stream";
            }
        }

        private static string FindBrowserExecutable()
        {
            string programFiles = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
            string programFilesX86 = Environment.GetEnvironmentVariable("ProgramFiles(x86)");
            string localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);

            string[] candidates = new string[]
            {
                CombineIfNotEmpty(programFiles, @"Google\Chrome\Application\chrome.exe"),
                CombineIfNotEmpty(programFilesX86, @"Google\Chrome\Application\chrome.exe"),
                CombineIfNotEmpty(localAppData, @"Google\Chrome\Application\chrome.exe"),
                ReadAppPathFromRegistry("chrome.exe"),
                CombineIfNotEmpty(programFilesX86, @"Microsoft\Edge\Application\msedge.exe"),
                CombineIfNotEmpty(programFiles, @"Microsoft\Edge\Application\msedge.exe"),
                CombineIfNotEmpty(localAppData, @"Microsoft\Edge\Application\msedge.exe"),
                ReadAppPathFromRegistry("msedge.exe")
            };

            for (int i = 0; i < candidates.Length; i++)
            {
                string path = candidates[i];
                if (!string.IsNullOrEmpty(path) && File.Exists(path))
                {
                    return path;
                }
            }

            return null;
        }

        private static string CombineIfNotEmpty(string baseDir, string relativePath)
        {
            if (string.IsNullOrEmpty(baseDir)) return null;
            return Path.Combine(baseDir, relativePath);
        }

        private static string ReadAppPathFromRegistry(string exeName)
        {
            string subKey = @"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\" + exeName;
            RegistryKey[] roots = new RegistryKey[] { Registry.LocalMachine, Registry.CurrentUser };
            for (int i = 0; i < roots.Length; i++)
            {
                try
                {
                    using (RegistryKey key = roots[i].OpenSubKey(subKey))
                    {
                        if (key != null)
                        {
                            object val = key.GetValue(null);
                            if (val != null)
                            {
                                string path = val.ToString().Trim().Trim('"');
                                if (!string.IsNullOrEmpty(path)) return path;
                            }
                        }
                    }
                }
                catch
                {
                    // Ignore registry access issues.
                }
            }
            return null;
        }
    }
}
