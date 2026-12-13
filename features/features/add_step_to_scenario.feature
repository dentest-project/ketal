Feature: Add a step to a scenario
  People allowed to write in a project add the steps of the project to the scenarios of its draft
  features. A step joins the steps of its kind, opening the group or following it with "And".

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"
    And the project "Rocket" has the given step "I am signed in as {username}"
    And the project "Rocket" has the given step "an account exists"
    And the project "Rocket" has the when step "I open the dashboard"
    And the project "Rocket" has the then step "I see {message}"
    And Alice created the private project "Shuttle"
    And the project "Shuttle" has the given step "a rocket is ready"

  Scenario: Adding steps in the order of their kind
    Given I am signed in as Alice
    When I want to add a step to scenario with:
      | feature  | Sign up                      |
      | scenario | Signing up                   |
      | step     | I am signed in as {username} |
    And I want to add a step to scenario with:
      | feature  | Sign up              |
      | scenario | Signing up           |
      | step     | I open the dashboard |
    And I want to add a step to scenario with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | step     | I see {message} |
    And I want to add a step to scenario with:
      | feature  | Sign up           |
      | scenario | Signing up        |
      | step     | an account exists |
    Then the answer contains:
      | scenarios' steps         | Given I am signed in as {username}, And an account exists, When I open the dashboard, Then I see {message} |
      | scenarios' steps' params | username, nothing, nothing, message                                                                        |

  Scenario: Steps of another project cannot be used
    Given I am signed in as Alice
    When I want to add a step to scenario with:
      | feature  | Sign up           |
      | scenario | Signing up        |
      | step     | a rocket is ready |
    Then it fails because the step does not exist

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to add a step to scenario with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | step     | I see {message} |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to add a step to scenario with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | step     | I see {message} |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to add a step to scenario with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | step     | I see {message} |
    Then it fails because the project is archived
