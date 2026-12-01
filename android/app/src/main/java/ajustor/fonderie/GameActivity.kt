package ajustor.fonderie

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.SharedPreferences
import android.media.AudioAttributes
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.os.VibrationAttributes
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import android.util.Log
import android.view.Choreographer
import android.view.MotionEvent
import android.view.VelocityTracker
import android.view.ViewConfiguration
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.viewinterop.AndroidView
import uniffi.fonderie.Game
import uniffi.fonderie.Request
import uniffi.fonderie.TabInfo
import kotlin.math.abs
import kotlin.math.exp

/**
 * Cycle de vie, boucle d'images et gestes. À chaque image, Rust avance le jeu
 * et renvoie les cellules modifiées, que `CellView` dessine ; la barre
 * d'onglets native est au-dessous.
 */
class GameActivity : ComponentActivity(), Choreographer.FrameCallback {
    private lateinit var game: Game
    private lateinit var view: CellView
    private lateinit var syncDialogs: SyncDialogs
    private lateinit var apkUpdates: ApkUpdates
    private lateinit var audio: GameAudio

    private var running = false
    private var lastFrameNanos = 0L
    private var firstResume = true

    private lateinit var prefs: SharedPreferences
    private var vibrator: Vibrator? = null
    private var lastVibration = 0L
    private var savedVibrations = true
    private var savedTips = 0u

    // Mesure des temps de rendu (moyennes sur quelques secondes, dans logcat).
    private var statFrames = 0
    private var statRustNanos = 0L
    private var statDrawNanos = 0L
    private var statSince = 0L

    private val tabs = mutableStateOf<List<TabInfo>>(emptyList())
    private val barVisible = mutableStateOf(false)

    // Geste en cours.
    /** CAPTURED : la zone touchée suit le doigt elle-même (curseur, carte). */
    private enum class Gesture { NONE, PRESS, CAPTURED, SCROLL, SWIPE }
    private var gesture = Gesture.NONE
    private var downX = 0f
    private var downY = 0f
    private var lastY = 0f
    private var scrollAcc = 0f
    private var velocity: VelocityTracker? = null
    private var touchSlop = 0

    /** Inertie du défilement, en lignes par seconde. */
    private var flingRows = 0f
    private var flingAcc = 0f

    /** Dernière vérification « demander la permission des rappels ». */
    private var lastPermissionCheck = 0L

    private val notificationPermission =
        registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    private val exportLauncher =
        registerForActivityResult(ActivityResultContracts.CreateDocument("application/json")) { uri ->
            if (uri == null) return@registerForActivityResult
            runCatching {
                val bytes = game.exportSave()
                contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
            }.onSuccess {
                game.notify("✦ Sauvegarde exportée", "À reprendre sur ordinateur avec --import")
            }.onFailure {
                game.notify("Export impossible", it.message ?: "erreur inconnue")
            }
        }

    private val importLauncher =
        registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
            if (uri == null) return@registerForActivityResult
            runCatching {
                val bytes = contentResolver.openInputStream(uri)?.use { it.readBytes() }
                    ?: error("fichier illisible")
                game.importSave(bytes)
            }.onSuccess {
                game.notify("✦ Sauvegarde importée", "L'ancienne partie est gardée en .bak")
            }.onFailure {
                game.notify("Import impossible", it.message ?: "erreur inconnue")
            }
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        game = Game(filesDir.absolutePath)
        syncDialogs = SyncDialogs(this, game)
        apkUpdates = ApkUpdates(this, game)
        apkUpdates.start()
        audio = GameAudio(this, game)
        prefs = getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        Reminders.ensureChannel(this)
        savedVibrations = prefs.getBoolean(PREF_VIBRATIONS, true)
        savedTips = prefs.getInt(PREF_TIPS, 0).toUInt()
        game.setVibrations(savedVibrations)
        game.setTipsSeen(savedTips)
        vibrator = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            (getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as VibratorManager).defaultVibrator
        } else {
            @Suppress("DEPRECATION")
            getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
        }
        view = CellView(this)
        view.setOnTouchListener { _, e -> onTouch(e) }
        touchSlop = ViewConfiguration.get(this).scaledTouchSlop
        val font = FontFamily(view.regular)
        setContent {
            // À partir d'Android 15, l'app s'affiche bord à bord : on garde le
            // jeu et la barre d'onglets hors des barres système et de l'encoche.
            Column(Modifier.fillMaxSize().background(Color.Black).safeDrawingPadding()) {
                AndroidView(factory = { view }, modifier = Modifier.weight(1f).fillMaxWidth())
                if (barVisible.value) {
                    TabBar(tabs.value, font) { game.selectTab(it) }
                }
            }
        }
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                game.back()
                if (game.shouldQuit()) finish()
            }
        })
    }

    override fun onResume() {
        super.onResume()
        if (!firstResume) {
            runCatching { game.resume() }.onFailure { Log.e(TAG, "reprise", it) }
        }
        firstResume = false
        Reminders.cancel(this, prefs)
        running = true
        lastFrameNanos = 0L
        Choreographer.getInstance().postFrameCallback(this)
        audio.start()
    }

    override fun onPause() {
        running = false
        // Arrière-plan : plus aucun son.
        audio.stop()
        Choreographer.getInstance().removeFrameCallback(this)
        runCatching { game.pause() }.onFailure { Log.e(TAG, "sauvegarde", it) }
        runCatching { Reminders.schedule(this, prefs, game.reminders()) }
            .onFailure { Log.e(TAG, "rappels", it) }
        super.onPause()
    }

    override fun doFrame(frameTimeNanos: Long) {
        if (!running) return
        Choreographer.getInstance().postFrameCallback(this)
        val interval = 1_000_000_000L / game.frameRate().toLong()
        // Petite tolérance : un écran 60 Hz cadencé à 30 images/s saute une vsync sur deux.
        if (lastFrameNanos != 0L && frameTimeNanos - lastFrameNanos < interval - 2_000_000L) return
        val dt = if (lastFrameNanos == 0L) 0f else (frameTimeNanos - lastFrameNanos) / 1e9f
        lastFrameNanos = frameTimeNanos

        if (gesture == Gesture.PRESS || gesture == Gesture.CAPTURED) game.touchHold()
        applyFling(dt)
        handleRequests()

        if (view.surfaceReady) {
            val cols = if (game.wantsDense()) DENSE_COLS else GAME_COLS
            val (c, r) = view.layoutFor(cols)
            val t0 = SystemClock.elapsedRealtimeNanos()
            view.grid.apply(game.frame(c.toUShort(), r.toUShort()))
            val t1 = SystemClock.elapsedRealtimeNanos()
            view.render()
            val t2 = SystemClock.elapsedRealtimeNanos()
            recordTimings(t1 - t0, t2 - t1, c * r)
        }
        vibrate(game.takeHaptic().toInt())
        persistSettings()
        askReminderPermission()
        val visible = game.barVisible()
        if (visible != barVisible.value) barVisible.value = visible
        if (visible) {
            val t = game.tabs()
            if (t != tabs.value) tabs.value = t
        }
        if (game.shouldQuit()) finish()
    }

    /** Vibration courte : légère (récolte, achat) ou plus marquée (comète, succès). */
    private fun vibrate(level: Int) {
        val v = vibrator ?: return
        if (level == 0 || !v.hasVibrator()) return
        val now = SystemClock.elapsedRealtime()
        // Récolte continue : pas plus d'une vibration légère toutes les 80 ms.
        if (level == 1 && now - lastVibration < 80) return
        lastVibration = now
        // Effets prédéfinis : réglés par le constructeur pour être bien sentis
        // (une impulsion de 12 ms à faible amplitude passe inaperçue sur
        // beaucoup de téléphones).
        val effect = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            VibrationEffect.createPredefined(
                if (level >= 2) VibrationEffect.EFFECT_HEAVY_CLICK else VibrationEffect.EFFECT_CLICK,
            )
        } else if (level >= 2) {
            VibrationEffect.createOneShot(40, VibrationEffect.DEFAULT_AMPLITUDE)
        } else {
            VibrationEffect.createOneShot(20, VibrationEffect.DEFAULT_AMPLITUDE)
        }
        // Retour tactile : suit le réglage « retour tactile » du téléphone.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            v.vibrate(effect, VibrationAttributes.createForUsage(VibrationAttributes.USAGE_TOUCH))
        } else {
            @Suppress("DEPRECATION")
            v.vibrate(effect, TOUCH_AUDIO)
        }
    }

    /**
     * Android 13+ : la permission des rappels est demandée une seule fois, la
     * première fois qu'un rappel serait utile (une attente en cours).
     */
    private fun askReminderPermission() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
        if (prefs.getBoolean(PREF_REMINDERS_ASKED, false)) return
        val now = SystemClock.elapsedRealtime()
        if (now - lastPermissionCheck < PERMISSION_CHECK_MS) return
        lastPermissionCheck = now
        if (checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED) {
            prefs.edit().putBoolean(PREF_REMINDERS_ASKED, true).apply()
            return
        }
        if (game.reminders().none { it.title != "Réserves pleines" }) return
        prefs.edit().putBoolean(PREF_REMINDERS_ASKED, true).apply()
        notificationPermission.launch(Manifest.permission.POST_NOTIFICATIONS)
    }

    private fun persistSettings() {
        val vib = game.vibrationsEnabled()
        val tips = game.tipsSeen()
        if (vib != savedVibrations || tips != savedTips) {
            savedVibrations = vib
            savedTips = tips
            prefs.edit()
                .putBoolean(PREF_VIBRATIONS, vib)
                .putInt(PREF_TIPS, tips.toInt())
                .apply()
        }
    }

    private fun recordTimings(rust: Long, draw: Long, cells: Int) {
        statFrames++
        statRustNanos += rust
        statDrawNanos += draw
        val now = SystemClock.elapsedRealtime()
        if (statSince == 0L) statSince = now
        if (now - statSince >= STATS_EVERY_MS) {
            Log.i(
                TAG,
                "rendu : %.1f images/s · Rust %.2f ms · dessin %.2f ms · %d cellules".format(
                    statFrames * 1000f / (now - statSince),
                    statRustNanos / 1e6f / statFrames,
                    statDrawNanos / 1e6f / statFrames,
                    cells,
                ),
            )
            statFrames = 0
            statRustNanos = 0
            statDrawNanos = 0
            statSince = now
        }
    }

    private fun handleRequests() {
        when (game.takeRequest()) {
            Request.EXPORT_SAVE -> exportLauncher.launch("fonderie-stellaire-save.json")
            Request.IMPORT_SAVE -> importLauncher.launch(arrayOf("*/*"))
            Request.SYNC -> syncDialogs.show()
            Request.PSEUDO -> syncDialogs.askPseudo()
            Request.OPEN_SITE -> openSite()
            Request.OPEN_UPDATE -> apkUpdates.show(auto = false)
            Request.UPDATE_AVAILABLE -> apkUpdates.show(auto = true)
            null -> {}
        }
    }

    /** Site du classement dans le navigateur. */
    private fun openSite() = openUrl(game.leaderboardInfo().site)

    private fun openUrl(url: String) {
        runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) }
            .onFailure { game.notify("Aucun navigateur", url) }
    }

    private fun applyFling(dt: Float) {
        if (gesture != Gesture.NONE || abs(flingRows) < 1f) {
            flingRows = 0f
            return
        }
        flingAcc += flingRows * dt
        val rows = flingAcc.toInt()
        if (rows != 0) {
            game.scrollBy(rows)
            flingAcc -= rows
        }
        flingRows *= exp(-FLING_FRICTION * dt)
    }

    private fun onTouch(e: MotionEvent): Boolean {
        if (e.actionIndex != 0 && e.actionMasked != MotionEvent.ACTION_MOVE) return true
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                flingRows = 0f
                flingAcc = 0f
                downX = e.x
                downY = e.y
                lastY = e.y
                scrollAcc = 0f
                velocity?.recycle()
                velocity = VelocityTracker.obtain().also { it.addMovement(e) }
                gesture = Gesture.PRESS
                val (col, row) = view.cellAt(e.x, e.y)
                game.touchDown(col.toUShort(), row.toUShort())
            }
            MotionEvent.ACTION_MOVE -> {
                velocity?.addMovement(e)
                if (gesture == Gesture.PRESS || gesture == Gesture.CAPTURED) {
                    val (col, row) = view.cellAt(e.x, e.y)
                    if (game.touchMove(col.toUShort(), row.toUShort())) {
                        gesture = Gesture.CAPTURED
                        return true
                    }
                }
                val dx = e.x - downX
                val dy = e.y - downY
                if (gesture == Gesture.PRESS && (abs(dx) > touchSlop || abs(dy) > touchSlop)) {
                    game.touchCancel()
                    gesture = if (abs(dy) >= abs(dx)) Gesture.SCROLL else Gesture.SWIPE
                    lastY = e.y
                }
                if (gesture == Gesture.SCROLL) {
                    // Doigt vers le haut : la liste descend.
                    scrollAcc += (lastY - e.y) / view.cellH
                    lastY = e.y
                    val rows = scrollAcc.toInt()
                    if (rows != 0) {
                        game.scrollBy(rows)
                        scrollAcc -= rows
                    }
                }
            }
            MotionEvent.ACTION_UP -> {
                velocity?.addMovement(e)
                when (gesture) {
                    Gesture.PRESS, Gesture.CAPTURED -> {
                        val (col, row) = view.cellAt(e.x, e.y)
                        game.touchUp(col.toUShort(), row.toUShort())
                    }
                    Gesture.SCROLL -> {
                        velocity?.computeCurrentVelocity(1000)
                        val vy = velocity?.yVelocity ?: 0f
                        flingRows = -vy / view.cellH
                    }
                    Gesture.SWIPE -> {
                        val dx = e.x - downX
                        if (abs(dx) > view.width * SWIPE_FRACTION) game.swipe(if (dx < 0) 1 else -1)
                    }
                    Gesture.NONE -> {}
                }
                gesture = Gesture.NONE
                velocity?.recycle()
                velocity = null
            }
            MotionEvent.ACTION_CANCEL -> {
                if (gesture == Gesture.PRESS || gesture == Gesture.CAPTURED) game.touchCancel()
                gesture = Gesture.NONE
                velocity?.recycle()
                velocity = null
            }
        }
        return true
    }

    companion object {
        private const val TAG = "Fonderie"
        private const val PREFS = "fonderie"
        /** Avant Android 13 : l'usage « sonification » correspond au retour tactile. */
        private val TOUCH_AUDIO: AudioAttributes = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_ASSISTANCE_SONIFICATION)
            .build()
        private const val PREF_VIBRATIONS = "vibrations"
        private const val PREF_TIPS = "tips_seen"
        private const val PREF_REMINDERS_ASKED = "reminders_asked"
        private const val PERMISSION_CHECK_MS = 10_000L
        private const val STATS_EVERY_MS = 5_000L
        /** Colonnes en portrait pour les écrans de jeu et pour les écrans denses. */
        private const val GAME_COLS = 44
        private const val DENSE_COLS = 88
        /** Part de la largeur à balayer pour changer d'onglet. */
        private const val SWIPE_FRACTION = 0.2f
        /** Freinage de l'inertie (par seconde). */
        private const val FLING_FRICTION = 3.5f
    }
}
