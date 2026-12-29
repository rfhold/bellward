while true do
    local ball = danger(0.5)
    if ball and me.can_roll then
        local x, y = ball.speed.x, ball.speed.y
        local speed = math.sqrt(x*x + y*y)
        if speed > 0 then
            roll(place(-y/speed, x/speed))
        else
            roll_away(ball.at)
        end
    end
    wait(0.1)
end
