Feature: Who am I
  Signed in people can see who they are signed in as.

  Background:
    Given these people are registered:
      | username | email             |
      | Alice    | alice@example.com |

  Scenario: A signed in person sees their account
    Given I am signed in as Alice
    When I ask who am I
    Then the answer contains:
      | username | Alice             |
      | email    | alice@example.com |

  Scenario: Someone who is not signed in
    Given I am not signed in
    When I ask who am I
    Then I am denied access
