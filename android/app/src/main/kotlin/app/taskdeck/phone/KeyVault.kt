package app.taskdeck.phone

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.UserManager
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.security.keystore.StrongBoxUnavailableException
import java.security.KeyStore
import java.security.KeyStoreException
import java.security.ProviderException
import java.security.UnrecoverableKeyException
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * The key vault (bridge.md §11.5, §12.5): an AES-256-GCM key of the Android Keystore per identity,
 * which wraps that identity's storage key `L_d` with `AD_L` as associated data. Rust calls the
 * three static methods through the class reference and method ids `JNI_OnLoad` stored; each
 * answers a status byte first: 0 ok, 1 not found, 2 cannot unwrap, 3 unavailable, 4 failed.
 *
 * The key is not bound to user authentication and not to an unlocked device (BRIDGE-KEY-004,
 * BRIDGE-KEY-006): jobs and reminders open the store while the phone is locked. Every array that
 * held key bytes is overwritten with zeros before the method returns (BRIDGE-GEN-007, BRIDGE-KEY-003).
 */
object KeyVault {
    private const val OK: Byte = 0
    private const val NOT_FOUND: Byte = 1
    private const val CANNOT_UNWRAP: Byte = 2
    private const val UNAVAILABLE: Byte = 3
    private const val FAILED: Byte = 4
    private const val PROVIDER = "AndroidKeyStore"
    private const val TRANSFORMATION = "AES/GCM/NoPadding"

    @Volatile private var app: Context? = null

    /** The application context, for the StrongBox feature and the unlock state. */
    fun attach(context: Context) {
        app = context.applicationContext
    }

    private fun keyStore(): KeyStore = KeyStore.getInstance(PROVIDER).apply { load(null) }

    /** §12.5's key, generated when the alias is absent. */
    private fun keyFor(ks: KeyStore, alias: String): SecretKey {
        (ks.getKey(alias, null) as? SecretKey)?.let { return it }
        val strongBox = Build.VERSION.SDK_INT >= 28 &&
            app?.packageManager?.hasSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE) == true
        if (strongBox) {
            try {
                return generate(alias, strongBox = true)
            } catch (e: StrongBoxUnavailableException) {
                // Generated again without StrongBox (§12.5).
            }
        }
        return generate(alias, strongBox = false)
    }

    private fun generate(alias: String, strongBox: Boolean): SecretKey {
        val spec = KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setKeySize(256)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setRandomizedEncryptionRequired(true)
            .setUserAuthenticationRequired(false)
        if (strongBox && Build.VERSION.SDK_INT >= 28) spec.setIsStrongBoxBacked(true)
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, PROVIDER)
        gen.init(spec.build())
        return gen.generateKey()
    }

    /** `wrap(alias, ad, key)`: status, then `iv[12] ‖ ciphertext[32] ‖ tag[16]` (61 bytes). */
    @JvmStatic
    fun wrap(alias: String, ad: ByteArray, key: ByteArray): ByteArray {
        var sealed: ByteArray? = null
        try {
            if (key.size != 32) return byteArrayOf(FAILED)
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.ENCRYPT_MODE, keyFor(keyStore(), alias))
            cipher.updateAAD(ad)
            sealed = cipher.doFinal(key)
            val iv = cipher.iv
            if (iv == null || iv.size != 12 || sealed.size != 48) return byteArrayOf(FAILED)
            val out = ByteArray(61)
            out[0] = OK
            System.arraycopy(iv, 0, out, 1, 12)
            System.arraycopy(sealed, 0, out, 13, 48)
            return out
        } catch (e: Throwable) {
            return byteArrayOf(status(e))
        } finally {
            key.fill(0)
            sealed?.fill(0)
        }
    }

    /** `unwrap(alias, ad, wrap)`: status, then the 32 key bytes (33 bytes). */
    @JvmStatic
    fun unwrap(alias: String, ad: ByteArray, wrap: ByteArray): ByteArray {
        var plain: ByteArray? = null
        try {
            if (wrap.size != 60) return byteArrayOf(CANNOT_UNWRAP)
            val ks = keyStore()
            if (!ks.containsAlias(alias)) return byteArrayOf(NOT_FOUND)
            val key = ks.getKey(alias, null) as? SecretKey ?: return byteArrayOf(NOT_FOUND)
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, wrap, 0, 12))
            cipher.updateAAD(ad)
            plain = cipher.doFinal(wrap, 12, 48)
            if (plain.size != 32) return byteArrayOf(FAILED)
            val out = ByteArray(33)
            out[0] = OK
            System.arraycopy(plain, 0, out, 1, 32)
            return out
        } catch (e: Throwable) {
            return byteArrayOf(status(e))
        } finally {
            plain?.fill(0)
        }
    }

    /** `delete(alias)`: the status byte alone. */
    @JvmStatic
    fun delete(alias: String): ByteArray {
        return try {
            val ks = keyStore()
            if (!ks.containsAlias(alias)) {
                byteArrayOf(NOT_FOUND)
            } else {
                ks.deleteEntry(alias)
                byteArrayOf(OK)
            }
        } catch (e: Throwable) {
            byteArrayOf(status(e))
        }
    }

    /** The status of a failure (bridge.md §11.5). */
    private fun status(e: Throwable): Byte = when (e) {
        is AEADBadTagException, is KeyPermanentlyInvalidatedException, is UnrecoverableKeyException -> CANNOT_UNWRAP
        is KeyStoreException, is ProviderException -> if (unlocked()) FAILED else UNAVAILABLE
        else -> FAILED
    }

    private fun unlocked(): Boolean {
        val um = app?.getSystemService(UserManager::class.java) ?: return true
        return um.isUserUnlocked
    }
}
