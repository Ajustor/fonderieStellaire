package ajustor.fonderie

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.os.SystemClock
import uniffi.fonderie.Reminder

/**
 * Rappels de fin d'attente (recherche, chantier, flotte…) : programmés à la
 * mise en arrière-plan avec le gestionnaire d'alarmes, annulés au retour.
 */
object Reminders {
    const val CHANNEL = "rappels"
    private const val PREF_COUNT = "reminders_scheduled"
    private const val EXTRA_TITLE = "title"
    private const val EXTRA_BODY = "body"
    private const val EXTRA_ID = "id"
    /** Au plus autant de rappels à la fois (plusieurs flottes en route). */
    private const val MAX = 8

    fun ensureChannel(ctx: Context) {
        val nm = ctx.getSystemService(NotificationManager::class.java)
        if (nm.getNotificationChannel(CHANNEL) != null) return
        val channel = NotificationChannel(CHANNEL, "Rappels", NotificationManager.IMPORTANCE_DEFAULT)
        channel.description = "Fin des recherches, des chantiers et des expéditions"
        nm.createNotificationChannel(channel)
    }

    fun schedule(ctx: Context, prefs: SharedPreferences, list: List<Reminder>) {
        cancel(ctx, prefs)
        val alarms = ctx.getSystemService(AlarmManager::class.java)
        val now = SystemClock.elapsedRealtime()
        val chosen = list.take(MAX)
        chosen.forEachIndexed { i, r ->
            val at = now + r.afterSecs.toLong() * 1000L
            alarms.setAndAllowWhileIdle(AlarmManager.ELAPSED_REALTIME_WAKEUP, at, pending(ctx, i, r))
        }
        prefs.edit().putInt(PREF_COUNT, chosen.size).apply()
    }

    /** Retour dans le jeu : plus de rappels en attente ni affichés. */
    fun cancel(ctx: Context, prefs: SharedPreferences) {
        val alarms = ctx.getSystemService(AlarmManager::class.java)
        for (i in 0 until prefs.getInt(PREF_COUNT, 0)) {
            alarms.cancel(pending(ctx, i, null))
        }
        prefs.edit().putInt(PREF_COUNT, 0).apply()
        ctx.getSystemService(NotificationManager::class.java).cancelAll()
    }

    private fun pending(ctx: Context, i: Int, r: Reminder?): PendingIntent {
        val intent = Intent(ctx, ReminderReceiver::class.java).putExtra(EXTRA_ID, i)
        if (r != null) {
            intent.putExtra(EXTRA_TITLE, r.title).putExtra(EXTRA_BODY, r.body)
        }
        return PendingIntent.getBroadcast(
            ctx,
            i,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    fun show(ctx: Context, intent: Intent) {
        val title = intent.getStringExtra(EXTRA_TITLE) ?: return
        val body = intent.getStringExtra(EXTRA_BODY) ?: ""
        ensureChannel(ctx)
        val open = PendingIntent.getActivity(
            ctx,
            0,
            Intent(ctx, GameActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_IMMUTABLE,
        )
        val n = Notification.Builder(ctx, CHANNEL)
            .setSmallIcon(R.drawable.ic_reminder)
            .setContentTitle(title)
            .setContentText(body)
            .setStyle(Notification.BigTextStyle().bigText(body))
            .setContentIntent(open)
            .setAutoCancel(true)
            .build()
        val nm = ctx.getSystemService(NotificationManager::class.java)
        if (nm.areNotificationsEnabled()) {
            nm.notify(intent.getIntExtra(EXTRA_ID, 0), n)
        }
    }
}

/** Réveil d'une alarme : affiche le rappel. */
class ReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Reminders.show(context, intent)
    }
}
