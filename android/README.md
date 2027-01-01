# APK de desarrollo ARM64

El empaquetado usa la actividad nativa de Android y la biblioteca de Bevy. Requiere Linux x86_64, Rust estable, Java 21 con `keytool`, `zip`, `binutils` y las herramientas de línea de comandos de Android. Configura `ANDROID_HOME` con el directorio del SDK. Si tienes definido `ANDROID_NDK_HOME`, debe apuntar al NDK que quieras usar.

Desde la raíz del repositorio, ejecuta lo siguiente.

```sh
rustup target add aarch64-linux-android
sdkmanager "platforms;android-35" "build-tools;35.0.0" "ndk;27.2.12479018" "platform-tools"
./scripts/android-debug.sh
adb install -r target/apk/NegrousPerunous-debug.apk
adb shell am start -n com.amehdfm.negrousperunous/android.app.NativeActivity
```

La compilación comprueba la exportación de la entrada nativa, la alineación y la firma del APK. Revisa en un dispositivo Android 9 o posterior el inicio horizontal, los controles táctiles y la persistencia del perfil después de cerrar y volver a abrir la aplicación.

El script conserva una clave local de depuración en el directorio de usuario de Android. Cada ejecutor efímero de CI puede generar una firma distinta. Para actualizar sin perder los datos, usa siempre la misma clave. Si `adb` indica que la firma es incompatible, evita desinstalar la aplicación con el perfil existente. Vuelve a compilar con la clave original o prueba en otro dispositivo. La distribución de producción requiere una clave independiente y desactivar el modo de depuración.
