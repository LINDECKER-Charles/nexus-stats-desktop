package io.nexusstats.credentials

import android.app.Activity
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import android.util.Base64
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import java.io.File
import java.io.FileNotFoundException
import java.security.KeyStore
import java.security.MessageDigest
import java.util.concurrent.Executors
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

private const val PROVIDER = "AndroidKeyStore"
private const val ALIAS = "nexus-stats.credentials.v1"
private const val ALGORITHM = "AES/GCM/NoPadding"
private const val IV_BYTES = 12

@TauriPlugin
class CredentialStore(activity: Activity) : Plugin(activity) {
    private val directory = activity.applicationContext.noBackupFilesDir
    // Keep keystore operations off the UI thread and serialize key creation and file updates.
    private val worker = Executors.newSingleThreadExecutor()

    private fun key(create: Boolean): SecretKey {
        val store = KeyStore.getInstance(PROVIDER).apply { load(null) }
        val existing = store.getKey(ALIAS, null)
        if (existing != null) return existing as SecretKey
        check(create)
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, PROVIDER)
        val purposes = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
        generator.init(
            KeyGenParameterSpec.Builder(ALIAS, purposes)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build()
        )
        return generator.generateKey()
    }

    private fun perform(invoke: Invoke, action: (AtomicFile, ByteArray) -> Unit) {
        worker.execute {
            try {
                val name = invoke.getArgs().getString("name").also { check(it.isNotBlank()) }
                val id = MessageDigest.getInstance("SHA-256").digest(name.toByteArray())
                val filename = Base64.encodeToString(id, Base64.NO_WRAP or Base64.URL_SAFE)
                action(AtomicFile(File(directory, "credential-v1-$filename")), id)
            } catch (_: Exception) {
                // Native exceptions and request payloads may contain sensitive data.
                invoke.reject("credential store unavailable")
            }
        }
    }

    @Command
    fun read(invoke: Invoke) = perform(invoke) { file, id ->
        val bytes = try {
            file.readFully()
        } catch (_: FileNotFoundException) {
            check(!file.baseFile.exists())
            invoke.resolve()
            return@perform
        }
        check(bytes.size >= IV_BYTES + 16)
        val cipher = Cipher.getInstance(ALGORITHM)
        val params = GCMParameterSpec(128, bytes, 0, IV_BYTES)
        cipher.init(Cipher.DECRYPT_MODE, key(false), params)
        cipher.updateAAD(id)
        val plaintext = cipher.doFinal(bytes, IV_BYTES, bytes.size - IV_BYTES)
        invoke.resolveObject(Base64.encodeToString(plaintext, Base64.NO_WRAP))
    }

    @Command
    fun write(invoke: Invoke) = perform(invoke) { file, id ->
        val data = Base64.decode(checkNotNull(invoke.getArgs().getString("data", null)), Base64.NO_WRAP)
        val cipher = Cipher.getInstance(ALGORITHM)
        cipher.init(Cipher.ENCRYPT_MODE, key(true))
        cipher.updateAAD(id)
        check(cipher.iv.size == IV_BYTES)
        val sealed = cipher.iv + cipher.doFinal(data)
        val output = file.startWrite()
        try {
            output.write(sealed)
            file.finishWrite(output)
        } catch (e: Exception) {
            file.failWrite(output)
            throw e
        }
        check(file.readFully().contentEquals(sealed))
        invoke.resolve()
    }

    @Command
    fun delete(invoke: Invoke) = perform(invoke) { file, _ ->
        file.delete()
        check(!file.baseFile.exists())
        invoke.resolve()
    }
}
